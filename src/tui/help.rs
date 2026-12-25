//! Popup that lists every keybind.

use crossterm::event::KeyCode;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    text::Line,
    widgets::{Block, Clear, Padding, Paragraph, Widget},
};

/// Preferred width of the popup, in columns.
const WIDTH: u16 = 64;
/// Width reserved for the key names, so that the descriptions line up.
const KEY_WIDTH: usize = 16;

/// Contents of the popup: each section has a title and its pairs of key and description. It must be
/// updated by hand whenever a keybind changes.
const SECTIONS: [(&str, &[(&str, &str)]); 6] = [
    ("General", &[
        ("K", "Show or hide this list"),
        ("Left / Right", "Move between panels"),
        ("F", "Find a file by name"),
        ("/", "Search inside the code"),
        ("N", "Create a new file"),
        ("E", "Open the file in the editor"),
        ("D", "Delete the file"),
        ("Shift+R", "Rename the file"),
        ("R", "Run the selected file"),
        ("X", "Stop the running program"),
        ("Q", "Quit, or leave reading mode"),
    ]),
    ("Explorer", &[
        ("Up / Down", "Move the selection"),
        ("Enter", "Open the file or toggle the folder"),
        ("Backspace", "Go to the parent folder"),
    ]),
    ("Source", &[
        ("Enter", "Start reading mode"),
        ("Up / Down", "Move line by line while reading"),
        ("Shift+Left/Right", "Scroll horizontally"),
    ]),
    ("Run confirmation", &[
        ("Enter", "Run the file"),
        ("Q", "Cancel"),
    ]),
    ("Program input (Output panel)", &[
        ("Enter", "Send the line"),
        ("Esc / Ctrl+C", "Stop the program"),
        ("Ctrl+D / Ctrl+Z", "Close the input"),
    ]),
    ("Search", &[
        ("Up / Down", "Move between results"),
        ("Enter", "Search, or open the result"),
        ("/", "Edit the query"),
        ("Esc", "Close while typing"),
        ("Q", "Close the results"),
    ]),
];

/// State of the keybind popup. It exists only while the popup is open.
#[derive(Default)]
pub struct Help {
    /// Number of lines scrolled down from the top.
    scroll: u16,
}

/// Input handling and drawing of the popup.
impl Help {
    /// Handles a key and returns whether the popup stays open. K, Q and Esc close it, and the
    /// arrows scroll it.
    ///
    /// The scroll is not limited here, because the size of the popup is only known in `render`.
    pub fn handle(&mut self, code: KeyCode) -> bool {
        match code {
            KeyCode::Char('k' | 'K' | 'q' | 'Q') | KeyCode::Esc => return false,
            KeyCode::Up => self.scroll = self.scroll.saturating_sub(1),
            KeyCode::Down => self.scroll = self.scroll.saturating_add(1),
            _ => {}
        }

        true
    }

    /// Draws the popup centred in `area`, shrinking it if there is not enough room.
    ///
    /// Also limits the scroll so that it cannot go past the last line, which is why it needs `&mut
    /// self`.
    pub fn render(&mut self, area: Rect, buf: &mut Buffer) {
        let mut lines = Vec::new();

        for (name, binds) in SECTIONS {
            if !lines.is_empty() {
                lines.push(Line::default());
            }

            lines.push(Line::styled(name, Style::default().fg(Color::LightGreen).bold()));

            for (key, action) in binds {
                lines.push(Line::from(format!("{key:<KEY_WIDTH$} {action}")));
            }
        }

        let total = lines.len() as u16;
        let width = WIDTH.min(area.width);
        let height = total.saturating_add(2).min(area.height);
        let popup = Rect::new(
            area.x + (area.width - width) / 2,
            area.y + (area.height - height) / 2,
            width,
            height,
        );

        self.scroll = self.scroll.min(total.saturating_sub(height.saturating_sub(2)));

        let block = Block::bordered()
            .title(" KEYBINDS ")
            .title_bottom(" Up/Down to scroll, K or Esc to close ")
            .border_style(Style::default().fg(Color::LightGreen).bold())
            .padding(Padding::horizontal(1));

        // Erases the panels underneath before drawing on top of them.
        Clear.render(popup, buf);
        Paragraph::new(lines)
            .scroll((self.scroll, 0))
            .block(block)
            .render(popup, buf);
    }
}
