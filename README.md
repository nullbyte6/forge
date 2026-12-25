# Forge

Forge is a terminal workspace for learning Rust, written in Rust. It started as a set of
small lessons and grew into a three-panel TUI where you can browse files, read
syntax-highlighted code and run it without leaving the terminal.

## Features

- **Explorer:** a file tree that follows external changes, with file creation, renaming and deletion.
- **Source:** syntax highlighting for many languages and a line-by-line reading mode.
- **Output:** runs the selected file after a confirmation, shows its log live and accepts typed input.
- **Search:** finds files by name or text inside the code.
- **Editor:** opens the current file in your own editor.

## Requirements

- Rust 1.89 or newer, with `rustc` and `cargo` available in your `PATH`.
- A C compiler, needed to build the Oniguruma library used for syntax highlighting.
- Optionally, the tools for the other languages you want to run (see [Running files](#running-files)).

## Getting started

```sh
git clone https://github.com/nullbyte6/forge.git
cd forge
cargo run
```

Forge opens the current directory by default. Pass a path to open another one:

```sh
cargo run -- path/to/project
```
