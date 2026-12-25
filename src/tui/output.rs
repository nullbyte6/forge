//! OUTPUT panel: runs a source file in the background and shows its log.
//! It takes no input; it only displays what the last run printed.

use std::{
    fs,
    io::{Read, Write},
    path::Path,
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver},
    thread,
    time::{Duration, Instant},
};

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    text::Line,
    widgets::{Block, Padding, Paragraph, Widget},
};

/// Longest a program may run before it is killed.
const TIMEOUT: Duration = Duration::from_secs(3);
/// Most bytes kept from each of stdout and stderr.
const LIMIT: u64 = 16 * 1024;

#[derive(Default)]
pub struct Output {
    title: String,
    log: String,
    /// Set while a run is in progress.
    pending: Option<Receiver<String>>,
}

impl Output {
    /// Starts running `path` on a worker thread. Ignored while a run is in progress.
    pub fn run(&mut self, path: &str) {
        if self.pending.is_some() {
            return;
        }

        let (sender, receiver) = mpsc::channel();
        let path = path.to_owned();

        self.title = Path::new(&path)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        self.log = format!("Running {}...", self.title);
        self.pending = Some(receiver);

        thread::spawn(move || {
            let log = execute(Path::new(&path)).unwrap_or_else(|error| format!("[error] {error}"));
            let _ = sender.send(log);
        });
    }

    /// Picks up the log once the worker has finished.
    pub fn poll(&mut self) {
        if let Some(log) = self.pending.as_ref().and_then(|receiver| receiver.try_recv().ok()) {
            self.log = log;
            self.pending = None;
        }
    }

    /// Draws the panel, wrapping long lines and keeping the end of the log visible.
    pub fn render(&self, area: Rect, buf: &mut Buffer, border: Style) {
        let title = if self.title.is_empty() {
            " OUTPUT ".to_owned()
        } else {
            format!(" OUTPUT - {} ", self.title)
        };

        let block = Block::bordered()
            .title(title)
            .border_style(border)
            .padding(Padding::horizontal(1));

        let inner = block.inner(area);
        let width = usize::from(inner.width.max(1));
        let mut lines: Vec<Line> = Vec::new();

        for line in self.log.lines() {
            let chars: Vec<char> = line.chars().collect();

            if chars.is_empty() {
                lines.push(Line::default());
            }

            for chunk in chars.chunks(width) {
                lines.push(Line::from(chunk.iter().collect::<String>()));
            }
        }

        let skip = lines.len().saturating_sub(usize::from(inner.height));

        Paragraph::new(lines.split_off(skip))
            .block(block)
            .render(area, buf);
    }
}

/// Picks how to run a file from its extension. New languages are added here.
fn execute(path: &Path) -> std::io::Result<String> {
    match path.extension().and_then(|extension| extension.to_str()) {
        Some("rs") => execute_rust(path),
        _ => Ok("[error] No runner for this file type".to_owned()),
    }
}

/// Compiles a lesson module (a file exposing `pub fn run()`) and runs it.
/// The wrapper `main` is piped to rustc; the binary lives in a temp directory.
fn execute_rust(path: &Path) -> std::io::Result<String> {
    let dir = std::env::temp_dir().join(format!("forge-run-{}", std::process::id()));
    fs::create_dir_all(&dir)?;

    let result = build_and_run(path, &dir.join(format!("lesson{}", std::env::consts::EXE_SUFFIX)));
    let _ = fs::remove_dir_all(&dir);

    result
}

fn build_and_run(path: &Path, binary: &Path) -> std::io::Result<String> {
    // Lessons may refer to themselves as `crate::<folder>::<file>`, so the
    // wrapper declares the module under that same path.
    let folder = name(path.parent().and_then(Path::file_name));
    let file = name(path.file_stem());
    let wrapper = format!(
        "mod {folder} {{ #[path = {:?}] pub mod {file}; }}\nfn main() {{ {folder}::{file}::run(); }}\n",
        path.display().to_string()
    );

    let mut compiler = Command::new("rustc")
        .args(["--edition", "2024", "--crate-name", "lesson", "-A", "warnings", "-o"])
        .arg(binary)
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    // Dropping the handle after writing closes stdin so rustc starts compiling.
    if let Some(mut stdin) = compiler.stdin.take() {
        stdin.write_all(wrapper.as_bytes())?;
    }

    let compiled = compiler.wait_with_output()?;

    if !compiled.status.success() {
        return Ok(String::from_utf8_lossy(&compiled.stderr).into_owned());
    }

    let child = Command::new(binary)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    capture(child)
}

/// A path component as text, used to name modules.
fn name(part: Option<&std::ffi::OsStr>) -> String {
    part.map(|part| part.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Collects a program's output. Its stdin stays open and empty, so a program
/// that asks for input blocks (showing its prompt once) until the timeout.
fn capture(mut child: Child) -> std::io::Result<String> {
    let stdout = child.stdout.take().map(drain);
    let stderr = child.stderr.take().map(drain);
    let start = Instant::now();

    let status = loop {
        if let Some(status) = child.try_wait()? {
            break Some(status);
        }

        if start.elapsed() >= TIMEOUT {
            child.kill()?;
            child.wait()?;
            break None;
        }

        thread::sleep(Duration::from_millis(20));
    };

    let mut log = String::new();

    for reader in [stdout, stderr].into_iter().flatten() {
        log.push_str(&reader.join().unwrap_or_default());
    }

    log.push_str(&match status {
        Some(status) => format!("\n[{status}]"),
        None => format!(
            "\n[stopped after {}s: still running or waiting for input]",
            TIMEOUT.as_secs()
        ),
    });

    Ok(log)
}

/// Reads a pipe on its own thread, up to `LIMIT` bytes.
fn drain(pipe: impl Read + Send + 'static) -> thread::JoinHandle<String> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = pipe.take(LIMIT).read_to_end(&mut bytes);
        String::from_utf8_lossy(&bytes).replace('\t', "    ")
    })
}
