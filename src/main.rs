//! Entry point of Forge, a terminal workspace for browsing, reading, editing and running code.
//!
//! - `tui` holds the whole terminal application.
//! - `boots` holds the Rust lessons. Forge does not call them itself, hence the `dead_code`
//!   allowance: they are compiled and run on demand by `tui::runner`.
//! - `menu` is the original text menu that launched the lessons before the TUI existed.

mod tui;
#[allow(dead_code)]
mod boots;
mod menu;

use tui::app::App;

/// Starts the application on the folder given as the first command line argument, or on the current
/// directory when there is none.
///
/// # Errors
///
/// Returns an error if the folder cannot be read, the terminal cannot be set up, or drawing or
/// reading events fails while the application runs.
fn main() -> std::io::Result<()> {
    let root: std::ffi::OsString = std::env::args_os()
        .nth(1)
        .unwrap_or_else(|| ".".into());
    let mut app: App = App::new(root.as_ref())?;
    app.run()
}