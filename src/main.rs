mod tui;
#[allow(dead_code)]
mod boots;
mod menu;

use tui::app::App;

fn main() -> std::io::Result<()> {
    let root: std::ffi::OsString = std::env::args_os()
        .nth(1)
        .unwrap_or_else(|| ".".into());
    let mut app: App = App::new(root.as_ref())?;
    app.run()
}