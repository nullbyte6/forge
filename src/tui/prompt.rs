//! Popup to create, delete and rename files.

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

/// Preferred width of the popup, in columns.
const WIDTH: u16 = 60;
/// Preferred height of the popup, in rows.
const HEIGHT: u16 = 6;

/// What the prompt will do when it is accepted.
enum Action {
    /// Create a file inside this folder.
    Create(PathBuf),
    /// Delete this file.
    Delete(PathBuf),
    /// Rename this file.
    Rename(PathBuf),
}

/// A change already made on disk, for the application to update its panels.
pub enum Change {
    /// This file was created.
    Created(PathBuf),
    /// This file was deleted.
    Removed(PathBuf),
    /// A file was renamed, from the first path to the second.
    Renamed(PathBuf, PathBuf),
}

/// Result of handling a key.
pub enum Reply {
    /// The prompt stays open.
    Open,
    /// The user cancelled and nothing changed.
    Closed,
    /// The action succeeded and the prompt can be closed.
    Done(Change),
}

/// State of the open popup.
pub struct Prompt {
    /// Action to perform when accepted.
    action: Action,
    /// Text typed by the user. Not used when deleting.
    input: String,
    /// Reason why the last attempt failed. Cleared when the text is edited.
    error: Option<String>,
}

/// Creation, input handling and drawing of the popup.
impl Prompt {
    /// Prompt for creating a file inside `dir`, with an empty name.
    pub fn create(dir: PathBuf) -> Self {
        Self::new(Action::Create(dir), String::new())
    }

    /// Prompt that asks for confirmation before deleting `path`.
    pub fn delete(path: PathBuf) -> Self {
        Self::new(Action::Delete(path), String::new())
    }

    /// Prompt for renaming `path`, which starts with its current name.
    pub fn rename(path: PathBuf) -> Self {
        let current = name(&path);
        Self::new(Action::Rename(path), current)
    }

    /// Shared constructor, without any error.
    fn new(action: Action, input: String) -> Self {
        Self {
            action,
            input,
            error: None,
        }
    }

    /// Handles a key and says what should happen to the prompt.
    ///
    /// When deleting, only Y accepts, while N and Esc cancel. In the other cases Enter accepts, Esc
    /// cancels and the rest edits the text. Ctrl shortcuts are ignored, except with Alt, because
    /// Windows reports AltGr as both.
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

    /// Performs the action. If it fails, the prompt stays open and shows the error so that the user
    /// can correct it.
    ///
    /// Deleting is permanent: the file does not go to the recycle bin.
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

    /// Draws the popup centred in `area`, with the text being typed and the last error, if any.
    ///
    /// If the text does not fit, its beginning is hidden so that the cursor stays visible.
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

        // Three columns are taken by the "> " marker and the cursor.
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

/// Returns the last part of the path, or the whole path if it has none, as with `C:\`.
fn name(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}

/// Checks that a typed name stays inside the folder where it will be used.
///
/// # Errors
///
/// Returns "Invalid name" if it is empty, is absolute, contains `..` or starts with `.` as a
/// folder. The colon is also rejected, since on Windows it denotes a drive or an alternate data
/// stream.
fn check(name: &str) -> io::Result<()> {
    let relative = Path::new(name)
        .components()
        .all(|part| matches!(part, Component::Normal(_)));

    if name.is_empty() || name.contains(':') || !relative {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Invalid name"));
    }

    Ok(())
}

/// Creates an empty file called `name` inside `dir`. The name can include subfolders, which are
/// created if they do not exist.
///
/// # Errors
///
/// Returns an error if the name is invalid or ends with a separator, if the file already exists, or
/// if the disk operation fails. `create_new` guarantees that an existing file is never overwritten.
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

/// Renames the file `from` to `to` within the same folder.
///
/// # Errors
///
/// Returns an error if the name is invalid or contains a separator, if another file already has
/// that name, or if the disk operation fails.
fn rename(from: &Path, to: &str) -> io::Result<Change> {
    check(to)?;

    if Path::new(to).components().count() != 1 || to.ends_with(['/', '\\']) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Invalid name"));
    }

    let target = from.with_file_name(to);

    // On Windows, changing only the case of a name finds the file itself, so an existing target is
    // a conflict only if it is a different file.
    if target.symlink_metadata().is_ok() && fs::canonicalize(&target)? != fs::canonicalize(from)? {
        return Err(io::Error::new(io::ErrorKind::AlreadyExists, "That name already exists"));
    }

    fs::rename(from, &target)?;

    Ok(Change::Renamed(from.to_path_buf(), target))
}
