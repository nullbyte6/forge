# Changelog

## 1.26.12 - 2026-12-25

- `0ed1cda` Added syntect dependency to Cargo
- `661165d` Added source.rs with source code block
- `6515a14` Added finally interaction upon enter
- `1426391` Update working on the syntax highlighting of the shown source code
- `84854f0` Update finished working on the source.rs Source struct and methods
- `c6f3a32` Added working file contents display
- `d1fa304` Added the logic for automatic file preview selection
- `ab20cc6` Fix executable not resolving paths
- `1b8e7dd` Update both source and app files, to hide warnings
- `0fbd80d` Added new GitHub theme, updated source code to work with syntax highlighting!
- `0737735` Update the current theme to a more vibrant one
- `cff3328` Added AGENTS.md with some* claude assistance
- `072e2c2` Add output panel that runs the selected lesson and logs it
- `9d0875b` Add left/right panel focus and line by line source reading
- `2a53298` Removed comments left by Claude
- `a7b916b` Update syntax highlighting colors to be brighter
- `3729aab` Add file explorer in place of the fixed lesson menu
- `08f2eac` Fix preview of binary, oversized and tab indented files
- `64a1462` Update source panel to highlight on demand and cache lines
- `bacef80` Add extended syntax definitions for more languages
- `25a173f` Add runners for more languages with live log, confirmation and cancel
- `f882bfc` Update close and quit keybind from esc to q
- `ad622f8` Add horizontal scroll and open in external editor
- `2e13b7f` Add file name and code search
- `4b336ed` Added type to declared var
- `5c17ed8` Update code formatting for better readability
- `b572f47` Update E keybind to open code files in VS Code with Notepad fallback
- `753456e` Add new file creation prompt with N keybind
- `b5f0685` Add file delete and rename with D and Shift+R keybinds
- `997ad98` Add auto refresh for external file changes
- `03f45e8` Add error handling and generic traits lessons, and interactive program input in the output panel
- `07354e2` Add C++ and Java runners
- `4c567c6` Fix Forge running itself and raw control codes in the output panel
- `4a8bab3` Fix typed input being consumed by the compiler
- `61613c7` Update increased max byte size to 2048x2048 per file
- `5de19a0` Add keybind list popup with K
- `f328aae` Update program versioning to 1.yy.MM
- `bdaa898` Add README with overview and setup
- `cd3d3e1` Add keybinds, runners and editor sections to README
- `0de793d` Add lessons, structure and license sections to README
- `9b2f27a` Add doc comments to the lessons and text menu
- `5210864` Add doc comments to the app, panels and popups
- `006fb57` Add doc comments to the runner, search and editor
- `3ea4ffa` Fix endless menus when the input is closed and control flow title
- `00a838c` Fix player2 label in the structs lesson

## 1.26.12 - 2026-12-24

- `c0f142a` Added introduction to collections, with vectors Vec<T>
- `48abb6b` Added first collections.rs exercise
- `682213b` Add use of generics into collections.rs
- `ef25d24` Add iterator exercise into collections.rs
- `6bff761` Update iterators exercise, manage_iterators in collections.rs
- `72f8c8c` Added HashMap exercise
- `0c03c27` Fix wrong order in HashMap exercise output
- `eaa9866` Added HashMap exercise with Iterators, practicing without drain()
- `e0f7bf9` Update finished the collections.rs block
- `5b0c30a` Update contents of both Cargo files for Ratatui
- `2c4f5a1` Added TUI files to build the Forge app
- `3f10daf` Added more dependencies into the mix, a little bit of this, a little bit of that
- `c2678dd` Added tui branch for all tui/ files
- `6d1c0c6` Added ready files for the Terminal User Interface
- `de8ff86` Update wired in the app into the main.rs
- `5a16bdd` Added working window for Forge
- `3d0328a` Remove unused ui.rs
- `7ebee80` Added version header to title
- `0fa6939` Added app's versioning and menu labels
- `896c851` Added app macro_rules for all entries in one list
- `ec2db6c` Added selected items and choices to TUI
- `6b530bc` Added selected items and choices to TUI pt2
- `71b2a82` Update item selection and fixed key press consumption
- `9601a4e` Update styling of the whole app
- `7b097a1` Added subtitle to header
- `955acc3` Fix an issue with drawing
- `702e120` Added first panel gridding
- `cb31cdd` Added last panel for full distribution

## 1.26.12 - 2026-12-23

- `7212505` Added first lesson on structs, properly, before lifetimes
- `9b2073d` Added all about core structs and impl methods
- `72ac13a` Added all about core structs and impl methods pt2
- `f0fd464` Added chained methods for structs impl method definitions
- `00a3107` Fix unused method in structs.rs
- `a06922f` Added lifetimes on structs
- `2f3e916` Fix some unwritten lines inside ownership, functions and structs.rs
- `4bd6391` Added enums.rs for Enums learning block setup
- `5d9750d` Added roadmap for the following: enums, collections, iterators, error handling and generics
- `9b6c019` Added enums introduction and parsing of parameters, moving on to Option

## 1.26.12 - 2026-12-22

- `f80beba` Added initial files for Forge, my own personal Rust learning experience
- `0793a15` Feat first goal, str vs String, printing arrays
- `f3cf6f8` Add second goal, iterator enumeration
- `1a0b7c3` Added feat of reaching a full working menu
- `b6d2d64` Update organization is best when code is clear to read
- `c7d9d10` Update rewritten small portions to apply better organized code
- `1748a2a` Added control flow lesson with loops, continue, break
- `3836b3e` Update main boots.rs
- `e652a57` Update menu.rs to hold main logic for lesson ran
- `98021a6` Update control_flow.rs with labeled loops concept
- `4b18ec7` Added setup for next lesson, functions
- `d946d7a` Added functions lesson with basic parameterizing
- `7a1742b` Added functions return values in tuples
- `e47b4ae` Update lesson finished on functions, moving on to ownership and borrowing
- `81e9ded` Fix missing boots.rs link to ownership.rs
- `e74bc96` Fix menu missing option on Ownership, ownership first exercise setup
- `88105ce` Update Borrowing lesson
- `85f89e8` Added final ownership and borrowing lessons, moving on to lifetimes
- `b8951f2` Added lifetimes exercises
- `03a4cff` Added lifetimes exercises and lessons, I'm tired
- `71098de` Add GNU GPL v3 license
