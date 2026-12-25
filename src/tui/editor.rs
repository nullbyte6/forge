use std::{
    fs::File,
    io::{self, Read},
    path::Path,
    process::{Command, ExitStatus},
};

pub fn open(path: &Path) -> io::Result<ExitStatus> {
    let configured = std::env::var("VISUAL")
        .or_else(|_| std::env::var("EDITOR"))
        .unwrap_or_default();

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

pub fn is_text(path: &Path) -> bool {
    let mut head = Vec::new();

    let read = File::open(path).and_then(|file| file.take(8192).read_to_end(&mut head));

    read.is_ok()
        && !head.contains(&0)
        && std::str::from_utf8(&head).map_or_else(|error| error.error_len().is_none(), |_| true)
}

fn launch(words: &[&str], path: &Path) -> io::Result<ExitStatus> {
    let run = |program: &str| Command::new(program).args(&words[1..]).arg(path).status();

    match run(words[0]) {
        Err(error) if cfg!(windows) && error.kind() == io::ErrorKind::NotFound => {
            run(&format!("{}.cmd", words[0]))
        }
        result => result,
    }
}
