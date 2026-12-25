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

struct Step {
    program: OsString,
    args: Vec<OsString>,
    input: Option<String>,
}

pub struct Plan {
    pub command: String,
    pub dir: PathBuf,
    steps: Vec<Step>,
    temp: Option<PathBuf>,
}

pub enum Event {
    Data(Vec<u8>),
    Done,
}

pub struct Job {
    pub events: Receiver<Event>,
    input: Sender<Option<Vec<u8>>>,
    cancel: Arc<AtomicBool>,
    worker: JoinHandle<()>,
}

impl Job {
    pub fn send(&self, data: Vec<u8>) {
        let _ = self.input.send(Some(data));
    }

    pub fn close_input(&self) {
        let _ = self.input.send(None);
    }

    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    pub fn stop(self) {
        self.cancel();
        drop(self.events);
        let _ = self.worker.join();
    }
}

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

fn build_dir() -> (PathBuf, PathBuf) {
    let temp = std::env::temp_dir().join(format!("forge-run-{}", std::process::id()));
    let binary = temp.join(format!("program{}", std::env::consts::EXE_SUFFIX));

    (temp, binary)
}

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

fn is_forge(root: &Path) -> bool {
    matches!(
        (fs::canonicalize(root), fs::canonicalize(env!("CARGO_MANIFEST_DIR"))),
        (Ok(root), Ok(own)) if root == own
    )
}

fn is_lesson(path: &Path) -> bool {
    fs::read_to_string(path)
        .is_ok_and(|code| code.lines().any(|line| line.starts_with("pub fn run()")))
}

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

    while readers.recv_timeout(Duration::from_millis(500)).is_ok() {}

    Ok(status)
}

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

#[cfg(windows)]
fn isolate(command: &mut Command) {
    use std::os::windows::process::CommandExt;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(unix)]
fn isolate(command: &mut Command) {
    use std::os::unix::process::CommandExt;

    command.process_group(0);
}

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
