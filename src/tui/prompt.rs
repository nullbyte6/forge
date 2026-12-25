use std::{
    fs::{self, OpenOptions},
    io,
    path::{Component, Path, PathBuf},
};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    text::Line,
    widgets::{Block, Clear, Padding, Paragraph, Widget, Wrap},
};

const WIDTH: u16 = 60;
const HEIGHT: u16 = 6;

enum Action {
    Create(PathBuf),
    Delete(PathBuf),
    Rename(PathBuf),
}

pub enum Change {
    Created(PathBuf),
    Removed(PathBuf),
    Renamed(PathBuf, PathBuf),
}

pub enum Reply {
    Open,
    Closed,
    Done(Change),
}

pub struct Prompt {
    action: Action,
    input: String,
    error: Option<String>,
}

impl Prompt {
    pub fn create(dir: PathBuf) -> Self {
        Self::new(Action::Create(dir), String::new())
    }

    pub fn delete(path: PathBuf) -> Self {
        Self::new(Action::Delete(path), String::new())
    }

    pub fn rename(path: PathBuf) -> Self {
        let current = name(&path);
        Self::new(Action::Rename(path), current)
    }

    fn new(action: Action, input: String) -> Self {
        Self {
            action,
            input,
            error: None,
        }
    }

    pub fn handle(&mut self, key: KeyEvent) -> Reply {
        let control = key.modifiers.contains(KeyModifiers::CONTROL)
            && !key.modifiers.contains(KeyModifiers::ALT);

        if matches!(self.action, Action::Delete(_)) {
            return match key.code {
                KeyCode::Char('y' | 'Y') => self.submit(),
                KeyCode::Char('n' | 'N') | KeyCode::Esc => Reply::Closed,
                _ => Reply::Open,
            };
        }

        match key.code {
            KeyCode::Esc => return Reply::Closed,
            KeyCode::Enter => return self.submit(),
            KeyCode::Backspace => {
                self.input.pop();
                self.error = None;
            }
            KeyCode::Char(c) if !control => {
                self.input.push(c);
                self.error = None;
            }
            _ => {}
        }

        Reply::Open
    }

    fn submit(&mut self) -> Reply {
        let result = match &self.action {
            Action::Create(dir) => create(dir, self.input.trim()),
            Action::Delete(path) => {
                fs::remove_file(path).map(|()| Change::Removed(path.clone()))
            }
            Action::Rename(path) => rename(path, self.input.trim()),
        };

        match result {
            Ok(change) => Reply::Done(change),
            Err(error) => {
                self.error = Some(error.to_string());
                Reply::Open
            }
        }
    }

    pub fn render(&self, area: Rect, buf: &mut Buffer) {
        let width = WIDTH.min(area.width);
        let height = HEIGHT.min(area.height);
        let popup = Rect::new(
            area.x + (area.width - width) / 2,
            area.y + (area.height - height) / 2,
            width,
            height,
        );

        let (title, label, hint) = match &self.action {
            Action::Create(dir) => (
                " NEW FILE ",
                format!("In: {}", name(dir)),
                " Enter to create, Esc to cancel ",
            ),
            Action::Delete(path) => (
                " DELETE FILE ",
                format!("Are you sure you want to remove {}?", name(path)),
                " y yes, n no ",
            ),
            Action::Rename(path) => (
                " RENAME FILE ",
                format!("Renaming: {}", name(path)),
                " Enter to rename, Esc to cancel ",
            ),
        };

        let block = Block::bordered()
            .title(title)
            .title_bottom(hint)
            .border_style(Style::default().fg(Color::LightGreen).bold())
            .padding(Padding::horizontal(1));

        let room = usize::from(block.inner(popup).width).saturating_sub(3);
        let skip = self.input.chars().count().saturating_sub(room);
        let input: String = self.input.chars().skip(skip).collect();

        let mut lines = vec![Line::from(label)];

        if !matches!(self.action, Action::Delete(_)) {
            lines.push(Line::from(format!("> {input}_")));
        }

        if let Some(error) = &self.error {
            lines.push(Line::styled(error.as_str(), Style::default().fg(Color::Red)));
        }

        Clear.render(popup, buf);
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .block(block)
            .render(popup, buf);
    }
}

fn name(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}

fn check(name: &str) -> io::Result<()> {
    let relative = Path::new(name)
        .components()
        .all(|part| matches!(part, Component::Normal(_)));

    if name.is_empty() || name.contains(':') || !relative {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Invalid name"));
    }

    Ok(())
}

fn create(dir: &Path, name: &str) -> io::Result<Change> {
    check(name)?;

    if name.ends_with(['/', '\\']) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Invalid name"));
    }

    let path = dir.join(name);

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    OpenOptions::new().write(true).create_new(true).open(&path)?;

    Ok(Change::Created(path))
}

fn rename(from: &Path, to: &str) -> io::Result<Change> {
    check(to)?;

    if Path::new(to).components().count() != 1 || to.ends_with(['/', '\\']) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Invalid name"));
    }

    let target = from.with_file_name(to);

    if target.symlink_metadata().is_ok() && fs::canonicalize(&target)? != fs::canonicalize(from)? {
        return Err(io::Error::new(io::ErrorKind::AlreadyExists, "That name already exists"));
    }

    fs::rename(from, &target)?;

    Ok(Change::Renamed(from.to_path_buf(), target))
}
