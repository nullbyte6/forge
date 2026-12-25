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

## Keybinds

Press `K` inside Forge to see the full list, including the search and program input keys.

| Key | Action |
| --- | --- |
| `Left` / `Right` | Move between panels |
| `Up` / `Down` | Move the selection, or the current line while reading |
| `Enter` | Open the file, toggle the folder or start reading mode |
| `Backspace` | Go to the parent folder in the explorer |
| `Shift+Left` / `Shift+Right` | Scroll the source horizontally |
| `F` | Find a file by name |
| `/` | Search inside the code |
| `N` | Create a new file |
| `E` | Open the file in the editor |
| `Shift+R` | Rename the file |
| `D` | Delete the file, after a confirmation |
| `R` | Run the selected file |
| `X` | Stop the running program |
| `Q` | Quit, or leave reading mode |

Letter keys are pressed without `Shift` unless shown otherwise.

While a program is running and the Output panel is focused, keys are sent to the program:
`Enter` sends the line, `Esc` or `Ctrl+C` stops it and `Ctrl+D` or `Ctrl+Z` closes its input.

## Running files

Select a file in the explorer and press `R`. Forge shows the command first and only runs it
once you press `Enter`.

| File | How it runs |
| --- | --- |
| Rust lesson (`.rs` with a top-level `pub fn run()`) | Compiled with `rustc`, then executed |
| Other `.rs` files inside a Cargo project, or `Cargo.toml` | `cargo run` |
| `.py` | `python` |
| `.js`, `.mjs`, `.cjs` | `node` |
| `.java` | `java` |
| `.cpp`, `.cc`, `.cxx` | Compiled with `g++ -std=c++20`, then executed |

Forge does not run its own project from inside itself, but its lessons work normally.

## Editor

`E` uses the `VISUAL` environment variable, then `EDITOR`. If neither is set, it tries VS Code
and falls back to Notepad on Windows or `vi` on other systems.
