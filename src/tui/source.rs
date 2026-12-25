//! Code viewer panel, with syntax highlighting.

use std::{
    fs::{metadata, read_to_string},
    io::ErrorKind,
    path::Path,
    sync::LazyLock,
    time::SystemTime,
};

use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Padding, Paragraph, Widget},
};

use syntect::{
    easy::HighlightLines,
    highlighting::{FontStyle, Theme},
    parsing::SyntaxSet,
};

use two_face::{syntax, theme};

/// Largest file that can be previewed: 4 MiB.
const MAX_BYTES: u64 = 2048 * 2048;
/// Lines longer than this many bytes are not highlighted and are cut to this many characters, since
/// minified files would be very slow otherwise.
const MAX_LINE: usize = 2000;
/// Columns moved by each horizontal scroll.
const SCROLL_STEP: u16 = 8;

/// Syntax definitions, including the extra languages of `two_face`. They are loaded once, on first
/// use.
static SYNTAXES: LazyLock<SyntaxSet> = LazyLock::new(syntax::extra_no_newlines);

/// GitHub colour theme, loaded once, on first use. It is meant for light backgrounds; `transform`
/// adapts its colours to a dark one.
static THEME: LazyLock<Theme> = LazyLock::new(|| {
    theme::extra()
        .get(theme::EmbeddedThemeName::Github)
        .clone()
});

/// State of the viewer. Lines are highlighted only when they need to be shown, and are then kept in
/// `lines`.
pub struct Source {
    /// Content of the file, or a message if it cannot be shown.
    code: String,
    /// Path of the loaded file.
    path: Option<String>,
    /// Modification date and size when it was loaded, used to detect changes.
    stamp: Option<(SystemTime, u64)>,
    /// Highlighter with the state left by the last processed line.
    highlighter: HighlightLines<'static>,
    /// Lines already highlighted, always from the start of the file.
    lines: Vec<Line<'static>>,
    /// Position in `code`, in bytes, of the first line not highlighted yet.
    offset: usize,
    /// Total number of lines in the file.
    total: usize,
    /// Columns scrolled to the right.
    scroll_x: u16,
    /// First visible line, counting from 0.
    scroll_y: usize,
    /// Line being read, counting from 0.
    current_line: usize,
    /// Whether reading mode is on, which highlights the current line and lets the arrows move it.
    reading: bool,
}

/// Loading, navigation, highlighting and drawing of the code.
impl Source {
    /// Creates an empty viewer.
    pub fn new() -> Self {
        Self {
            code: String::new(),
            path: None,
            stamp: None,
            highlighter: HighlightLines::new(SYNTAXES.find_syntax_plain_text(), &THEME),
            lines: Vec::new(),
            offset: 0,
            total: 0,
            scroll_x: 0,
            scroll_y: 0,
            current_line: 0,
            reading: false,
        }
    }

    /// Loads a file and goes back to its beginning. Reading mode is not changed.
    ///
    /// The language is looked up by the full file name (for files such as `Makefile`), then by
    /// extension, and then by the first line (for scripts that start with `#!`). If none matches,
    /// it is shown as plain text.
    pub fn load(&mut self, path: &Path) {
        self.stamp = Self::stamp(path);
        self.code = Self::read(path);
        self.path = Some(path.display().to_string());

        let syntax = [path.file_name(), path.extension()]
            .into_iter()
            .flatten()
            .filter_map(|part| part.to_str())
            .find_map(|part| SYNTAXES.find_syntax_by_extension(part))
            .or_else(|| SYNTAXES.find_syntax_by_first_line(self.code.lines().next()?))
            .unwrap_or_else(|| SYNTAXES.find_syntax_plain_text());

        self.highlighter = HighlightLines::new(syntax, &THEME);
        self.lines.clear();
        self.offset = 0;
        self.total = self.code.lines().count();

        self.scroll_x = 0;
        self.scroll_y = 0;
        self.current_line = 0;
    }

    /// Goes back to the initial state, with no file.
    pub fn clear(&mut self) {
        *self = Self::new();
    }

    /// Reloads the file if it has changed on disk, keeping the position as far as the new length
    /// allows.
    pub fn sync(&mut self) {
        let Some(path) = self.path.clone() else {
            return;
        };
        let path = Path::new(&path);

        if Self::stamp(path) == self.stamp {
            return;
        }

        let (line, x, y) = (self.current_line, self.scroll_x, self.scroll_y);

        self.load(path);
        self.current_line = line.min(self.total.saturating_sub(1));
        self.scroll_x = x;
        self.scroll_y = y.min(self.current_line);
    }

    /// Returns the modification date and size of a file, or `None` if they cannot be read.
    fn stamp(path: &Path) -> Option<(SystemTime, u64)> {
        let data = metadata(path).ok()?;

        Some((data.modified().ok()?, data.len()))
    }

    /// Reads a file for display, replacing each tab with four spaces.
    ///
    /// It never fails: folders, binary files, files that are too large and errors produce a message
    /// that is shown in place of the code.
    fn read(path: &Path) -> String {
        match metadata(path) {
            Ok(data) if !data.is_file() => return "[not a regular file]".to_owned(),
            Ok(data) if data.len() > MAX_BYTES => {
                return format!("[file too large to preview: {} KB]", data.len() / 1024);
            }
            Err(error) => return format!("[error] {error}"),
            Ok(_) => {}
        }

        match read_to_string(path) {
            Ok(code) if code.contains('\0') => "[binary file]".to_owned(),
            Ok(code) => code.replace('\t', "    "),
            Err(error) if error.kind() == ErrorKind::InvalidData => "[binary file]".to_owned(),
            Err(error) => format!("[error] {error}"),
        }
    }

    /// Returns the path of the loaded file.
    pub fn path(&self) -> Option<&str> {
        self.path.as_deref()
    }

    /// Returns whether reading mode is on.
    pub fn is_reading(&self) -> bool {
        self.reading
    }

    /// Turns reading mode on or off.
    pub fn set_reading(&mut self, reading: bool) {
        self.reading = reading;
    }

    /// Moves to the previous line, stopping at the first.
    pub fn line_up(&mut self) {
        self.current_line = self.current_line.saturating_sub(1);
    }

    /// Moves to the next line, stopping at the last.
    pub fn line_down(&mut self) {
        let last = self.total.saturating_sub(1);
        self.current_line = (self.current_line + 1).min(last);
    }

    /// Jumps to a line, counting from 0, and turns on reading mode. Up to five previous lines are
    /// left visible for context.
    pub fn go_to(&mut self, line: usize) {
        self.current_line = line.min(self.total.saturating_sub(1));
        self.scroll_y = self.current_line.saturating_sub(5);
        self.reading = true;
    }

    /// Scrolls the code to the left, stopping at the edge.
    pub fn scroll_left(&mut self) {
        self.scroll_x = self.scroll_x.saturating_sub(SCROLL_STEP);
    }

    /// Scrolls the code to the right, up to `MAX_LINE` columns.
    pub fn scroll_right(&mut self) {
        self.scroll_x = self.scroll_x.saturating_add(SCROLL_STEP).min(MAX_LINE as u16);
    }

    /// Highlights the lines still pending until there are `end` of them, or the file ends.
    ///
    /// They have to be processed in order, because the colour of a line may depend on the previous
    /// ones, as in a multiline comment. Each line gets its number at the start.
    fn highlight_until(&mut self, end: usize) {
        while self.lines.len() < end {
            let Some(raw) = self.code[self.offset..].split_inclusive('\n').next() else {
                break;
            };

            self.offset += raw.len();
            let line = raw.trim_end_matches(['\n', '\r']);

            let number = Span::styled(
                format!("{:>4} ", self.lines.len() + 1),
                Style::default().fg(Color::DarkGray),
            );
            let mut spans = vec![number];

            let fragments = if line.len() <= MAX_LINE {
                self.highlighter.highlight_line(line, &SYNTAXES).ok()
            } else {
                None
            };

            match fragments {
                Some(fragments) => {
                    for (style, content) in fragments {
                        spans.push(Span::styled(content.to_owned(), Self::transform_style(style)));
                    }
                }
                None => spans.push(Span::raw(line.chars().take(MAX_LINE).collect::<String>())),
            }

            self.lines.push(Line::from(spans));
        }
    }

    /// Draws the visible part of the code.
    ///
    /// First it adjusts the vertical scroll so that the current line is visible, and highlights the
    /// lines that are missing. In reading mode, it paints a bar over the current line at the end.
    pub fn render(&mut self, area: Rect, buf: &mut ratatui::buffer::Buffer, border: Style) {
        // Four rows are taken by the border and the padding, two at each end.
        let height = usize::from(area.height.saturating_sub(4));

        if self.current_line < self.scroll_y {
            self.scroll_y = self.current_line;
        } else if height > 0 && self.current_line - self.scroll_y >= height {
            self.scroll_y = self.current_line - height + 1;
        }

        self.highlight_until(self.scroll_y + height);

        let end = (self.scroll_y + height).min(self.lines.len());
        let visible = self.lines[self.scroll_y.min(end)..end].to_vec();

        let title = self.path()
            .and_then(|path| Path::new(path).file_name())
            .and_then(|name| name.to_str())
            .unwrap_or("No file loaded");

        let hint = if self.reading { "[reading, q to leave] " } else { "" };

        Paragraph::new(visible)
            .block(
                Block::bordered()
                    .title(format!(" SOURCE - {title} {hint}"))
                    .border_style(border)
                    .padding(Padding::new(1, 1, 1, 1)),
            )
            .scroll((0, self.scroll_x))
            .render(area, buf);

        if self.reading && height > 0 {
            let bar = Rect::new(
                area.x + 1,
                area.y + 2 + (self.current_line - self.scroll_y) as u16,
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

    /// Adapts a theme colour to a dark background.
    ///
    /// Adding the same amount to the three components turns dark colours into light ones while
    /// keeping the differences between them, and therefore the hue. Colours that are already light
    /// are not shifted. The result is then moved 20% closer to white.
    fn transform(color: syntect::highlighting::Color) -> Color {
        let max = color.r.max(color.g).max(color.b);
        let min = color.r.min(color.g).min(color.b);
        let offset = 255u8.saturating_sub(max).saturating_sub(min);

        let brighten = |value: u8| -> u8 {
            let value = value.saturating_add(offset);
            value + ((255 - value) as f32 * 0.2) as u8
        };

        Color::Rgb(
            brighten(color.r),
            brighten(color.g),
            brighten(color.b),
        )
    }

    /// Converts the bold, italic and underline styles of `syntect` to those of Ratatui.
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

    /// Converts a complete `syntect` style to Ratatui. The background is ignored, so that the
    /// terminal's own is kept.
    fn transform_style(style: syntect::highlighting::Style) -> Style {
        Style::default()
            .fg(Self::transform(style.foreground))
            .add_modifier(Self::transform_font_style(style.font_style))
    }
}
