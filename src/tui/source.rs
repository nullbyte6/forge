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

    pub fn scroll_left(&mut self) {
        self.scroll_x = self.scroll_x.saturating_sub(1);
    }

    pub fn scroll_right(&mut self) {
        self.scroll_x = self.scroll_x.saturating_add(1);
    }

    pub fn set_current_line(&mut self, line: u16) {
        self.current_line = line;
    }

    fn highlight(&self) -> Result<Vec<Line<'_>>, Box<dyn std::error::Error>> {
        let syntax_set = SyntaxSet::load_defaults_nonewlines();
        let syntax = syntax_set
            .find_syntax_by_extension("rs")
            .expect("Rust syntax is available");

        let theme_set = ThemeSet::load_defaults();
        let theme = theme_set
            .themes
            .get("base16-ocean.dark")
            .expect("default theme is available");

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
            Err(_) => return,
        };

        let title = self.path()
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
        let (r, g, b) = (color.r, color.g, color.b);

        let colors = [
            (Color::Black, (0, 0, 0)),
            (Color::Rgb(128, 0, 0), (128, 0, 0)),
            (Color::Rgb(0, 128, 0), (0, 128, 0)),
            (Color::Rgb(128, 128, 0), (128, 128, 0)),
            (Color::Rgb(0, 0, 128), (0, 0, 128)),
            (Color::Rgb(128, 0, 128), (128, 0, 128)),
            (Color::Rgb(0, 128, 128), (0, 128, 128)),
            (Color::Gray, (192, 192, 192)),
            (Color::DarkGray, (128, 128, 128)),
            (Color::Red, (255, 0, 0)),
            (Color::Green, (0, 255, 0)),
            (Color::Yellow, (255, 255, 0)),
            (Color::Blue, (0, 0, 255)),
            (Color::Magenta, (255, 0, 255)),
            (Color::Cyan, (0, 255, 255)),
            (Color::White, (255, 255, 255)),
        ];

        colors
            .iter()
            .min_by_key(|(_, (cr, cg, cb))| {
                let dr = r as i32 - cr;
                let dg = g as i32 - cg;
                let db = b as i32 - cb;

                dr * dr + dg * dg + db * db
            })
            .map(|(color, _)| *color)
            .unwrap_or(Color::White)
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
