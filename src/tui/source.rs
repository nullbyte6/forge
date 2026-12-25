//! SOURCE panel: syntax highlighted view of the selected file, with a
//! reading mode that moves a full width bar line by line.

use std::{fs::read_to_string, sync::LazyLock};

use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Padding, Paragraph, Widget},
};

use syntect::{
    easy::HighlightLines,
    highlighting::FontStyle,
    parsing::SyntaxSet,
};

use two_face::theme;

/// Loaded once: the panel is redrawn on every key press.
static SYNTAXES: LazyLock<SyntaxSet> = LazyLock::new(SyntaxSet::load_defaults_nonewlines);

pub struct Source {
    code: String,
    path: Option<String>,
    scroll_x: u16,
    scroll_y: u16,
    current_line: u16,
    /// True while the user is inside the panel reading line by line.
    reading: bool,
}

impl Source {
    pub fn new(code: String) -> Self {
        Self {
            code,
            path: None,
            scroll_x: 0,
            scroll_y: 0,
            current_line: 0,
            reading: false,
        }
    }

    pub fn load(&mut self, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        let updated_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(path);

        self.code = read_to_string(&updated_path)?;
        self.path = Some(updated_path.display().to_string());

        self.scroll_x = 0;
        self.scroll_y = 0;
        self.current_line = 0;

        Ok(())
    }

    pub fn path(&self) -> Option<&str> {
        self.path.as_deref()
    }

    pub fn is_reading(&self) -> bool {
        self.reading
    }

    pub fn set_reading(&mut self, reading: bool) {
        self.reading = reading;
    }

    pub fn line_up(&mut self) {
        self.current_line = self.current_line.saturating_sub(1);
    }

    pub fn line_down(&mut self) {
        let last = self.code.lines().count().saturating_sub(1) as u16;
        self.current_line = self.current_line.saturating_add(1).min(last);
    }

    fn highlight(&self) -> Result<Vec<Line<'_>>, Box<dyn std::error::Error>> {
        let syntax = self.path()
            .and_then(|path| std::path::Path::new(path).extension())
            .and_then(|extension| extension.to_str())
            .and_then(|extension| SYNTAXES.find_syntax_by_extension(extension))
            .unwrap_or_else(|| SYNTAXES.find_syntax_plain_text());

        let theme_set = theme::extra();
        let theme = theme_set.get(theme::EmbeddedThemeName::Dracula);

        let mut highlighter = HighlightLines::new(syntax, theme);
        let mut highlighted_lines = Vec::new();

        for (index, line) in self.code.lines().enumerate() {
            let fragments = highlighter.highlight_line(line, &SYNTAXES)?;

            let mut spans = Vec::new();
            let number_style = Style::default()
                .fg(Color::DarkGray);

            spans.push(Span::styled(
                format!("{:>4} ", index + 1),
                number_style,
            ));

            for (style, content) in fragments {
                spans.push(Span::styled(content, Self::transform_style(style)));
            }

            highlighted_lines.push(Line::from(spans));
        }

        Ok(highlighted_lines)
    }

    pub fn render(&mut self, area: Rect, buf: &mut ratatui::buffer::Buffer, border: Style) {
        // Border plus padding take two rows at the top and two at the bottom.
        let height = area.height.saturating_sub(4);

        // Scroll just enough to keep the current line visible.
        if self.current_line < self.scroll_y {
            self.scroll_y = self.current_line;
        } else if height > 0 && self.current_line - self.scroll_y >= height {
            self.scroll_y = self.current_line - height + 1;
        }

        let lines = match self.highlight() {
            Ok(lines) => lines,
            Err(error) => {
                eprintln!("Syntax highlighting error: {error}");
                return;
            }
        };

        let title = self.path()
            .and_then(|path| std::path::Path::new(path).file_name())
            .and_then(|name| name.to_str())
            .unwrap_or("No file loaded");

        let hint = if self.reading { "[reading, Esc to leave] " } else { "" };

        Paragraph::new(lines)
            .block(
                Block::bordered()
                    .title(format!(" SOURCE - {title} {hint}"))
                    .border_style(border)
                    .padding(Padding::new(1, 1, 1, 1)),
            )
            .scroll((self.scroll_y, self.scroll_x))
            .render(area, buf);

        if self.reading && height > 0 {
            // Spans everything between the side borders, padding included.
            let bar = Rect::new(
                area.x + 1,
                area.y + 2 + (self.current_line - self.scroll_y),
                area.width.saturating_sub(2),
                1,
            );

            for position in bar.positions() {
                if let Some(cell) = buf.cell_mut(position) {
                    cell.set_style(
                        Style::default()
                            .fg(Color::Black)
                            .bg(Color::Yellow)
                            .add_modifier(Modifier::BOLD),
                    );
                }
            }
        }
    }

    fn transform(color: syntect::highlighting::Color) -> Color {
        Color::Rgb(color.r, color.g, color.b)
    }

    fn transform_font_style(font_style: FontStyle) -> Modifier {
        let mut modifier = Modifier::empty();

        if font_style.contains(FontStyle::BOLD) {
            modifier |= Modifier::BOLD;
        }

        if font_style.contains(FontStyle::ITALIC) {
            modifier |= Modifier::ITALIC;
        }

        if font_style.contains(FontStyle::UNDERLINE) {
            modifier |= Modifier::UNDERLINED;
        }

        modifier
    }

    fn transform_style(style: syntect::highlighting::Style) -> Style {
        Style::default()
            .fg(Self::transform(style.foreground))
            .add_modifier(Self::transform_font_style(style.font_style))
    }
}
