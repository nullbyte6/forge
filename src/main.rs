mod tui;
mod boots;
mod menu;

use tui::app::App;

fn main() -> std::io::Result<()> {
    let mut app = App::new()?;
    app.run()
}