use std::fs::read_to_string;

use ratatui::{
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Padding, Paragraph, Widget},
};

use syntect::{
    easy::HighlightLines,
    highlighting::{FontStyle, ThemeSet},
    parsing::SyntaxSet,
};

use two_face::theme;

pub struct Source {
    code: String,
    path: Option<String>,
    scroll_x: u16,
    scroll_y: u16,
    current_line: u16,
}

impl Source {
    pub fn new(code: String) -> Self {
        Self {
            code,
            path: None,
            scroll_x: 0,
            scroll_y: 0,
            current_line: 0,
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

    pub fn scroll_up(&mut self) {
        self.scroll_y = self.scroll_y.saturating_sub(1);
    }

    pub fn scroll_down(&mut self) {
        self.scroll_y = self.scroll_y.saturating_add(1);
    }

    pub fn set_current_line(&mut self, line: u16) {
        self.current_line = line;
    }

    fn highlight(&self) -> Result<Vec<Line<'_>>, Box<dyn std::error::Error>> {
        let syntax_set = SyntaxSet::load_defaults_nonewlines();
        let syntax = self.path()
            .and_then(|path| std::path::Path::new(path).extension())
            .and_then(|extension| extension.to_str())
            .and_then(|extension| syntax_set.find_syntax_by_extension(extension))
            .unwrap_or_else(|| syntax_set.find_syntax_plain_text());

        let theme_set = theme::extra();
        let theme = theme_set.get(theme::EmbeddedThemeName::Dracula);

        let mut highlighter = HighlightLines::new(syntax, theme);
        let mut highlighted_lines = Vec::new();

        for (index, line) in self.code.lines().enumerate() {
            let fragments = highlighter.highlight_line(line, &syntax_set)?;

            let mut spans = Vec::new();
            let number_style = Style::default()
                .fg(Color::DarkGray);

            spans.push(Span::styled(
                format!("{:>4} ", index + 1),
                number_style,
            ));

            for (style, content) in fragments {
                let mut ratatui_style = Self::transform_style(style);

                if index == self.current_line as usize {
                    ratatui_style = ratatui_style.add_modifier(Modifier::REVERSED);
                }

                spans.push(Span::styled(content, ratatui_style));
            }

            highlighted_lines.push(Line::from(spans));
        }

        Ok(highlighted_lines)
    }

    pub fn render(&self, area: ratatui::layout::Rect, buf: &mut ratatui::buffer::Buffer) {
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

        Paragraph::new(lines)
            .block(
                Block::bordered()
                    .title(format!(" SOURCE - {title} "))
                    .padding(Padding::new(1, 1, 1, 1)),
            )
            .scroll((self.scroll_y, self.scroll_x))
            .render(area, buf);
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
