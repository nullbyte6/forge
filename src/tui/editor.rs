//! Opening files in an external editor.

use std::{
    fs::File,
    io::{self, Read},
    path::Path,
    process::{Command, ExitStatus},
};

/// Opens `path` in the user's editor and waits until it is closed.
///
/// The editor is taken from the `VISUAL` variable, or from `EDITOR` if that one is not set. If
/// neither gives a command, VS Code is tried first, and Notepad (Windows) or `vi` (other systems)
/// if VS Code is not installed.
///
/// # Errors
///
/// Returns an error if the editor cannot be started. An editor that starts but fails is reported
/// through its exit status.
pub fn open(path: &Path) -> io::Result<ExitStatus> {
    let configured = std::env::var("VISUAL")
        .or_else(|_| std::env::var("EDITOR"))
        .unwrap_or_default();

    // The variable may be a plain path, possibly with spaces, or a command with arguments.
    let words: Vec<&str> = if Path::new(&configured).is_file() {
        vec![&configured]
    } else {
        configured.split_whitespace().collect()
    };

    if !words.is_empty() {
        return launch(&words, path);
    }

    match launch(&["code", "--wait"], path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            launch(&[if cfg!(windows) { "notepad" } else { "vi" }], path)
        }
        result => result,
    }
}

/// Guesses whether a file is text by reading only its first 8 KiB.
///
/// Text must be valid UTF-8 without null bytes. A character cut in half by the 8 KiB limit is
/// accepted: `error_len` is `None` when the data merely ends too early. Files that cannot be read
/// are not considered text.
pub fn is_text(path: &Path) -> bool {
    let mut head = Vec::new();

    let read = File::open(path).and_then(|file| file.take(8192).read_to_end(&mut head));

    read.is_ok()
        && !head.contains(&0)
        && std::str::from_utf8(&head).map_or_else(|error| error.error_len().is_none(), |_| true)
}

/// Runs the command `words`, adding `path` as the last argument, and waits for it to finish.
///
/// On Windows, a program that is not found is retried with the `.cmd` extension, because tools such
/// as VS Code are installed as `code.cmd`.
///
/// # Errors
///
/// Returns an error if the program cannot be started.
///
/// # Panics
///
/// Panics if `words` is empty.
fn launch(words: &[&str], path: &Path) -> io::Result<ExitStatus> {
    let run = |program: &str| Command::new(program).args(&words[1..]).arg(path).status();

    match run(words[0]) {
        Err(error) if cfg!(windows) && error.kind() == io::ErrorKind::NotFound => {
            run(&format!("{}.cmd", words[0]))
        }
        result => result,
    }
}
