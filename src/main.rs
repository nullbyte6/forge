mod tui;
mod boots;
mod menu;

use tui::app::App;

fn main() {
    let mut app: App = App::new();
    app.run();
}