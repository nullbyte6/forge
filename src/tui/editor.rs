use std::{
    io,
    path::Path,
    process::{Command, ExitStatus},
};

pub fn open(path: &Path) -> io::Result<ExitStatus> {
    let configured = std::env::var("VISUAL")
        .or_else(|_| std::env::var("EDITOR"))
        .unwrap_or_default();

    let mut words: Vec<&str> = if Path::new(&configured).is_file() {
        vec![&configured]
    } else {
        configured.split_whitespace().collect()
    };

    if words.is_empty() {
        words.push(if cfg!(windows) { "notepad" } else { "vi" });
    }

    let launch = |program: &str| Command::new(program).args(&words[1..]).arg(path).status();

    match launch(words[0]) {
        Err(error) if cfg!(windows) && error.kind() == io::ErrorKind::NotFound => {
            launch(&format!("{}.cmd", words[0]))
        }
        result => result,
    }
}
