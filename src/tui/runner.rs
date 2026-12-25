//! Running files in the background.
//!
//! `plan` decides which commands a file needs and `start` runs them in a separate thread. That
//! thread reports to the interface through the channels held by `Job`, so the interface never
//! blocks.

use std::{
    ffi::{OsStr, OsString},
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, ExitStatus, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, Sender, SyncSender},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

/// One command of a plan.
struct Step {
    /// Program to run.
    program: OsString,
    /// Arguments of the program.
    args: Vec<OsString>,
    /// Text to send to its standard input, which is closed right after.
    input: Option<String>,
}

/// Everything needed to run a file, ready to be shown to the user before starting.
pub struct Plan {
    /// Readable description of what will be run.
    pub command: String,
    /// Working directory of every step.
    pub dir: PathBuf,
    /// Commands to run in order. If one fails, the rest are skipped.
    steps: Vec<Step>,
    /// Temporary folder for the compiled program, created before the first step and deleted at the
    /// end.
    temp: Option<PathBuf>,
}

/// What a job reports to the interface.
pub enum Event {
    /// Bytes printed by the program, or a final message from Forge.
    Data(Vec<u8>),
    /// The job has finished. It is always the last event.
    Done,
}

/// Handle to a run in progress.
pub struct Job {
    /// Output of the program and end notice.
    pub events: Receiver<Event>,
    /// Data for the program's standard input. `None` closes it.
    input: Sender<Option<Vec<u8>>>,
    /// Flag shared with the thread that asks it to stop.
    cancel: Arc<AtomicBool>,
    /// Thread that runs the plan.
    worker: JoinHandle<()>,
}

/// Control of the run from the interface.
impl Job {
    /// Sends data to the program's standard input. Ignored if the job has already finished.
    pub fn send(&self, data: Vec<u8>) {
        let _ = self.input.send(Some(data));
    }

    /// Closes the program's standard input.
    pub fn close_input(&self) {
        let _ = self.input.send(None);
    }

    /// Asks the thread to stop the program and returns immediately.
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    /// Stops the program and waits until the thread has finished and cleaned up.
    ///
    /// The event channel is closed before waiting: it has limited room, so if it were full and
    /// nobody read it, the program's threads would block forever.
    pub fn stop(self) {
        self.cancel();
        drop(self.events);
        let _ = self.worker.join();
    }
}

/// Decides how to run a file from its extension.
///
/// - Python, JavaScript and Java files are passed to their interpreter or launcher.
/// - C++ files are compiled with `g++` and then run.
/// - Rust lessons are compiled on their own with `rustc`.
/// - Other Rust files, and `Cargo.toml` itself, run the project they belong to with `cargo run`.
///
/// Nothing is run here.
///
/// # Errors
///
/// Returns a message if there is no way to run the file, or if it would launch Forge inside itself.
pub fn plan(path: &Path) -> Result<Plan, String> {
    let dir = path.parent().unwrap_or(path).to_path_buf();
    let extension = path.extension().and_then(OsStr::to_str).unwrap_or_default();
    let manifest_dir = path
        .ancestors()
        .skip(1)
        .find(|dir| dir.join("Cargo.toml").is_file());

    match extension {
        "py" => Ok(script("python", path, dir)),
        "js" | "mjs" | "cjs" => Ok(script("node", path, dir)),
        "java" => Ok(script("java", path, dir)),
        "cpp" | "cc" | "cxx" => Ok(cpp(path, dir)),
        "rs" if is_lesson(path) => Ok(lesson(path, dir)),
        _ => match manifest_dir {
            Some(root) if extension == "rs" || path.ends_with("Cargo.toml") => {
                if is_forge(root) {
                    Err("Forge cannot run itself from inside Forge".to_owned())
                } else {
                    Ok(cargo(root))
                }
            }
            _ => Err("No runner for this file type".to_owned()),
        },
    }
}

/// Starts running a plan in a new thread and returns the handle to control it.
///
/// The event channel holds up to 64 messages. When it is full the program has to wait, which
/// prevents memory from growing without limit if it prints faster than the interface reads.
pub fn start(plan: Plan) -> Job {
    let (sender, events) = mpsc::sync_channel(64);
    let (input, typed) = mpsc::channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&cancel);
    let worker = thread::spawn(move || work(plan, &sender, &typed, &flag));

    Job {
        events,
        input,
        cancel,
        worker,
    }
}

/// Plan for a file that a single program can run directly.
fn script(program: &str, path: &Path, dir: PathBuf) -> Plan {
    let file = path.file_name().unwrap_or_default();

    Plan {
        command: format!("{program} {}", file.to_string_lossy()),
        dir,
        steps: vec![Step {
            program: program.into(),
            args: vec![path.into()],
            input: None,
        }],
        temp: None,
    }
}

/// Returns the temporary folder for compiled programs and the path of the executable inside it. The
/// name includes the process id, so that several open copies of Forge do not collide.
fn build_dir() -> (PathBuf, PathBuf) {
    let temp = std::env::temp_dir().join(format!("forge-run-{}", std::process::id()));
    let binary = temp.join(format!("program{}", std::env::consts::EXE_SUFFIX));

    (temp, binary)
}

/// Plan for a C++ file: compile it with `g++` in C++20 mode and run the result.
fn cpp(path: &Path, dir: PathBuf) -> Plan {
    let (temp, binary) = build_dir();
    let file = path.file_name().unwrap_or_default();

    Plan {
        command: format!(
            "g++ -std=c++20 {}, then the built program",
            file.to_string_lossy()
        ),
        dir,
        steps: vec![
            Step {
                program: "g++".into(),
                args: vec!["-std=c++20".into(), path.into(), "-o".into(), binary.clone().into()],
                input: None,
            },
            Step {
                program: binary.into(),
                args: Vec::new(),
                input: None,
            },
        ],
        temp: Some(temp),
    }
}

/// Plan that runs `cargo run` in the root of a project.
fn cargo(root: &Path) -> Plan {
    Plan {
        command: "cargo run".to_owned(),
        dir: root.to_path_buf(),
        steps: vec![Step {
            program: "cargo".into(),
            args: vec!["run".into()],
            input: None,
        }],
        temp: None,
    }
}

/// Returns whether `root` is the project this very executable was built from. The path is recorded
/// at compile time, and both are normalised before being compared.
fn is_forge(root: &Path) -> bool {
    matches!(
        (fs::canonicalize(root), fs::canonicalize(env!("CARGO_MANIFEST_DIR"))),
        (Ok(root), Ok(own)) if root == own
    )
}

/// Returns whether a Rust file is a lesson, meaning that it has a line starting with `pub fn
/// run()`.
fn is_lesson(path: &Path) -> bool {
    fs::read_to_string(path)
        .is_ok_and(|code| code.lines().any(|line| line.starts_with("pub fn run()")))
}

/// Plan for a lesson, which has no `main` of its own.
///
/// It compiles a small wrapper, sent to `rustc` through standard input, that includes the file as a
/// module and calls its `run` function. The module is nested inside another one named after its
/// folder, so that paths such as `crate::boots::enums` still work.
fn lesson(path: &Path, dir: PathBuf) -> Plan {
    let (temp, binary) = build_dir();
    let folder = module(path.parent().and_then(Path::file_name));
    let file = module(path.file_stem());
    let wrapper = format!(
        "mod {folder} {{ #[path = {:?}] pub mod {file}; }}\nfn main() {{ {folder}::{file}::run(); }}\n",
        path.display().to_string()
    );

    let mut args: Vec<OsString> = ["--edition", "2024", "--crate-name", "lesson", "-A", "warnings", "-o"]
        .map(OsString::from)
        .to_vec();
    args.push(binary.clone().into());
    args.push("-".into());

    Plan {
        command: format!(
            "rustc (wrapper calling {file}::run), then the built program",
        ),
        dir,
        steps: vec![
            Step {
                program: "rustc".into(),
                args,
                input: Some(wrapper),
            },
            Step {
                program: binary.into(),
                args: Vec::new(),
                input: None,
            },
        ],
        temp: Some(temp),
    }
}

/// Turns a file or folder name into a valid Rust module name: unsupported characters become `_`,
/// and one is added at the start if the name does not begin with a letter or `_`.
fn module(part: Option<&OsStr>) -> String {
    let name: String = part
        .map(|part| part.to_string_lossy().into_owned())
        .unwrap_or_default()
        .replace(|c: char| !c.is_alphanumeric() && c != '_', "_");

    if name.starts_with(|c: char| c.is_alphabetic() || c == '_') {
        name
    } else {
        format!("_{name}")
    }
}

/// Body of the background thread: runs the steps in order and reports how it ended.
///
/// It stops at the first step that fails, cannot be started or is cancelled. The temporary folder
/// is always deleted, and the final message and `Event::Done` are sent last.
fn work(
    plan: Plan,
    sender: &SyncSender<Event>,
    typed: &Receiver<Option<Vec<u8>>>,
    cancel: &AtomicBool,
) {
    if let Some(temp) = &plan.temp {
        let _ = fs::create_dir_all(temp);
    }

    let mut message = String::new();

    for (index, step) in plan.steps.iter().enumerate() {
        // Only the last step is the user's program; a compiler must not consume
        // what was typed, so it stays queued until the program starts.
        let interactive = index + 1 == plan.steps.len();

        match execute(step, &plan.dir, sender, typed, cancel, interactive) {
            Ok(Some(status)) => {
                message = format!("\n[{status}]");

                if !status.success() {
                    break;
                }
            }
            Ok(None) => {
                message = "\n[cancelled]".to_owned();
                break;
            }
            Err(error) => {
                let program = step.program.to_string_lossy();
                message = format!("\n[error] could not run {program}: {error}");
                break;
            }
        }
    }

    if let Some(temp) = &plan.temp {
        let _ = fs::remove_dir_all(temp);
    }

    let _ = sender.send(Event::Data(message.into_bytes()));
    let _ = sender.send(Event::Done);
}

/// Runs one step until it ends or is cancelled, forwarding everything it prints.
///
/// Every 20 ms it checks whether the process has ended, whether it has to be cancelled and, if
/// `interactive`, whether there is typed text to deliver. Returns the exit status, or `None` if it
/// was cancelled.
///
/// The two Python variables make its output appear immediately and in UTF-8.
///
/// # Errors
///
/// Returns an error if the program cannot be started, or if communicating with it fails.
fn execute(
    step: &Step,
    dir: &Path,
    sender: &SyncSender<Event>,
    typed: &Receiver<Option<Vec<u8>>>,
    cancel: &AtomicBool,
    interactive: bool,
) -> io::Result<Option<ExitStatus>> {
    if cancel.load(Ordering::Relaxed) {
        return Ok(None);
    }

    let mut command = Command::new(&step.program);
    command
        .args(&step.args)
        .current_dir(dir)
        .env("PYTHONUNBUFFERED", "1")
        .env("PYTHONUTF8", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    isolate(&mut command);

    let mut child = command.spawn()?;

    let mut stdin = child.stdin.take();

    if let Some(input) = &step.input
        && let Some(mut pipe) = stdin.take()
    {
        pipe.write_all(input.as_bytes())?;
    }

    let (finished, readers) = mpsc::channel();

    if let Some(pipe) = child.stdout.take() {
        forward(pipe, sender.clone(), finished.clone());
    }

    if let Some(pipe) = child.stderr.take() {
        forward(pipe, sender.clone(), finished.clone());
    }

    // With the original dropped, the channel closes once both readers have finished.
    drop(finished);

    let status = loop {
        if let Some(status) = child.try_wait()? {
            break Some(status);
        }

        if cancel.load(Ordering::Relaxed) {
            kill_tree(&mut child);
            break None;
        }

        if interactive {
            feed(&mut stdin, typed);
        }

        thread::sleep(Duration::from_millis(20));
    };

    // Waits for the last output to be read. The timeout covers a grandchild process that keeps the
    // pipes open after the program has ended.
    while readers.recv_timeout(Duration::from_millis(500)).is_ok() {}

    Ok(status)
}

/// Delivers the pending typed text to the program without waiting for more.
///
/// A `None` message closes the input by dropping the pipe. Text that arrives after that is
/// discarded, and write errors are ignored because the program may have just ended.
fn feed(stdin: &mut Option<ChildStdin>, typed: &Receiver<Option<Vec<u8>>>) {
    for message in typed.try_iter() {
        match (message, stdin.as_mut()) {
            (Some(data), Some(pipe)) => {
                let _ = pipe.write_all(&data).and_then(|()| pipe.flush());
            }
            _ => *stdin = None,
        }
    }
}

/// Starts a thread that reads a pipe of the program and sends its contents as events.
///
/// It ends when the pipe is closed, when reading fails or when nobody is listening anymore, and
/// then notifies through `finished`. Standard output and standard error each use their own, so
/// neither can block the other.
fn forward(
    mut pipe: impl Read + Send + 'static,
    sender: SyncSender<Event>,
    finished: mpsc::Sender<()>,
) {
    thread::spawn(move || {
        let mut buffer = [0; 4096];

        while let Ok(read) = pipe.read(&mut buffer) {
            if read == 0 || sender.send(Event::Data(buffer[..read].to_vec())).is_err() {
                break;
            }
        }

        let _ = finished.send(());
    });
}

/// Prevents the program from opening its own console window or touching the one Forge uses.
#[cfg(windows)]
fn isolate(command: &mut Command) {
    use std::os::windows::process::CommandExt;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

/// Puts the program in its own process group, so that `kill_tree` can stop it together with its
/// children.
#[cfg(unix)]
fn isolate(command: &mut Command) {
    use std::os::unix::process::CommandExt;

    command.process_group(0);
}

/// Stops the program and every process it has started.
///
/// Uses `taskkill /T` on Windows and a signal to the whole process group on Unix. The direct `kill`
/// is a fallback in case that command fails, and `wait` releases the resources of the process.
fn kill_tree(child: &mut Child) {
    #[cfg(windows)]
    let mut killer = {
        let mut killer = Command::new("taskkill");
        killer.args(["/T", "/F", "/PID", &child.id().to_string()]);
        killer
    };

    #[cfg(unix)]
    let mut killer = {
        let mut killer = Command::new("kill");
        killer.args(["-KILL", "--", &format!("-{}", child.id())]);
        killer
    };

    let _ = killer
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let _ = child.kill();
    let _ = child.wait();
}
