//! Search by file name and by content. Reading the disk happens in a separate thread so that the
//! interface never blocks.

use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver},
    },
    thread,
};

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    widgets::{Block, HighlightSpacing, List, ListItem, ListState, StatefulWidget},
};

/// Folders that are not searched.
const SKIPPED: [&str; 3] = [".git", "target", "node_modules"];
/// Maximum number of files considered in a search.
const MAX_FILES: usize = 20_000;
/// Maximum number of results shown.
const MAX_HITS: usize = 500;
/// Files larger than this many bytes are skipped when searching their content.
const MAX_BYTES: u64 = 1024 * 1024;

/// What is being searched.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// File names. The results are filtered as the query is typed.
    Files,
    /// Text inside the files. The search starts when Enter is pressed.
    Content,
}

/// One search result.
#[derive(Clone)]
pub struct Hit {
    /// File it belongs to.
    pub path: PathBuf,
    /// Matching line, counting from 0. `None` when searching by file name.
    pub line: Option<usize>,
    /// Text shown in the list.
    label: String,
}

/// State of the open search.
pub struct Search {
    /// What is being searched.
    kind: Kind,
    /// Folder to search in.
    root: PathBuf,
    /// Text typed by the user.
    query: String,
    /// Whether the keys edit the query. Always true when searching by file name.
    typing: bool,
    /// Every file in the folder, unfiltered. Used only when searching by file name.
    files: Vec<Hit>,
    /// Results shown.
    hits: Vec<Hit>,
    /// Selected result and scroll position of the list.
    state: ListState,
    /// Channel through which the results of the search in progress will arrive.
    pending: Option<Receiver<Vec<Hit>>>,
    /// Flag that tells the current thread to stop.
    cancel: Arc<AtomicBool>,
}

/// Query editing, navigation and drawing of the search.
impl Search {
    /// Opens an empty search. When searching by file name, it starts listing the files right away.
    pub fn new(kind: Kind, root: &Path) -> Self {
        let mut search = Self {
            kind,
            root: root.to_path_buf(),
            query: String::new(),
            typing: true,
            files: Vec::new(),
            hits: Vec::new(),
            state: ListState::default(),
            pending: None,
            cancel: Arc::default(),
        };

        if kind == Kind::Files {
            search.spawn(list_files);
        }

        search
    }

    /// Returns whether the keys should edit the query.
    pub fn is_typing(&self) -> bool {
        self.typing
    }

    /// Goes back to editing the query, keeping the current results.
    pub fn edit_query(&mut self) {
        self.typing = true;
    }

    /// Adds a character to the query and updates the file filter.
    pub fn push(&mut self, c: char) {
        self.query.push(c);
        self.filter();
    }

    /// Deletes the last character of the query and updates the file filter.
    pub fn pop(&mut self) {
        self.query.pop();
        self.filter();
    }

    /// Handles Enter. If a content query is being typed, it starts the search and returns `None`;
    /// an empty query does nothing. Otherwise it returns the selected result, if there is one.
    pub fn submit(&mut self) -> Option<Hit> {
        if self.kind == Kind::Content && self.typing {
            if !self.query.is_empty() {
                let query = self.query.to_lowercase();
                self.typing = false;
                self.hits.clear();
                self.state.select(None);
                self.spawn(move |root, cancel| find_text(root, &query, cancel));
            }

            return None;
        }

        self.state
            .selected()
            .and_then(|index| self.hits.get(index))
            .cloned()
    }

    /// Selects the next result, going back to the first after the last.
    pub fn next(&mut self) {
        self.move_by(1);
    }

    /// Selects the previous result, going to the last from the first.
    pub fn previous(&mut self) {
        self.move_by(self.hits.len().saturating_sub(1));
    }

    /// Collects the results of the background search if they have arrived, without waiting. Called
    /// once per frame.
    pub fn poll(&mut self) {
        let Some(found) = self.pending.as_ref().and_then(|receiver| receiver.try_recv().ok()) else {
            return;
        };

        self.pending = None;

        if self.kind == Kind::Files {
            self.files = found;
            self.filter();
        } else {
            self.hits = found;
            self.state.select((!self.hits.is_empty()).then_some(0));
        }
    }

    /// Draws the query in the title, the results as a list, and the number of results at the
    /// bottom.
    pub fn render(&mut self, area: Rect, buf: &mut Buffer, border: Style) {
        let name = match self.kind {
            Kind::Files => "FIND FILE",
            Kind::Content => "SEARCH CODE",
        };
        let cursor = if self.typing { "_" } else { "" };

        let status = if self.pending.is_some() {
            " searching... ".to_owned()
        } else if self.typing {
            format!(" {} results, Esc to close ", self.hits.len())
        } else {
            format!(" {} results, / to edit, q to close ", self.hits.len())
        };

        let items: Vec<ListItem> = self
            .hits
            .iter()
            .map(|hit| ListItem::new(hit.label.as_str()))
            .collect();

        let list = List::new(items)
            .highlight_style(
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::LightGreen)
                    .bold(),
            )
            .highlight_spacing(HighlightSpacing::Always)
            .highlight_symbol("> ")
            .block(
                Block::bordered()
                    .border_style(border)
                    .title(format!(" {name}: {}{cursor} ", self.query))
                    .title_bottom(status),
            );

        StatefulWidget::render(list, area, buf, &mut self.state);
    }

    /// Keeps the files whose relative path contains the query, ignoring case, and selects the
    /// first. Does nothing when searching content.
    fn filter(&mut self) {
        if self.kind != Kind::Files {
            return;
        }

        let query = self.query.to_lowercase();

        self.hits = self
            .files
            .iter()
            .filter(|hit| hit.label.to_lowercase().contains(&query))
            .take(MAX_HITS)
            .cloned()
            .collect();
        self.state.select((!self.hits.is_empty()).then_some(0));
    }

    /// Moves the selection `steps` results down, wrapping around at the end.
    fn move_by(&mut self, steps: usize) {
        if let Some(index) = self.state.selected() {
            self.state.select(Some((index + steps) % self.hits.len()));
        }
    }

    /// Runs `work` in a new thread and keeps the channel where its results will arrive.
    ///
    /// The previous search is cancelled first, and the new one gets its own flag, so that
    /// cancelling one never affects the other.
    fn spawn(&mut self, work: impl FnOnce(&Path, &AtomicBool) -> Vec<Hit> + Send + 'static) {
        self.cancel.store(true, Ordering::Relaxed);
        self.cancel = Arc::default();

        let (sender, receiver) = mpsc::channel();
        let cancel = Arc::clone(&self.cancel);
        let root = self.root.clone();

        thread::spawn(move || {
            let _ = sender.send(work(&root, &cancel));
        });

        self.pending = Some(receiver);
    }
}

/// Prevents an abandoned search from continuing to read the disk.
impl Drop for Search {
    /// Tells the current thread to stop, without waiting for it.
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

/// Lists the files below `root`, in no particular order.
///
/// Uses a list of pending folders instead of recursion. Folders in `SKIPPED`, symbolic links and
/// anything that cannot be read are left out. If it is cancelled or reaches `MAX_FILES`, it returns
/// what it has found so far.
fn walk(root: &Path, cancel: &AtomicBool) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut dirs = vec![root.to_path_buf()];

    while let Some(dir) = dirs.pop() {
        let Ok(children) = fs::read_dir(dir) else {
            continue;
        };

        for child in children.flatten() {
            if cancel.load(Ordering::Relaxed) || files.len() >= MAX_FILES {
                return files;
            }

            let Ok(kind) = child.file_type() else {
                continue;
            };

            if kind.is_file() {
                files.push(child.path());
            } else if kind.is_dir()
                && !SKIPPED.iter().any(|name| child.file_name() == *name)
            {
                dirs.push(child.path());
            }
        }
    }

    files
}

/// Returns `path` relative to `root`, always with `/` as the separator.
fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

/// Lists every file as a result, sorted by relative path ignoring case. Used to search by file
/// name.
fn list_files(root: &Path, cancel: &AtomicBool) -> Vec<Hit> {
    let mut hits: Vec<Hit> = walk(root, cancel)
        .into_iter()
        .map(|path| Hit {
            label: relative(root, &path),
            line: None,
            path,
        })
        .collect();

    hits.sort_by_cached_key(|hit| hit.label.to_lowercase());
    hits
}

/// Searches for `query` in the content of the files, ignoring case, with one result per matching
/// line. The query must already be in lowercase.
///
/// Files that are too large, binary or not valid UTF-8 are skipped. It stops when it is cancelled
/// or reaches `MAX_HITS`. The label shows the path, the line number counting from 1, and the first
/// 120 characters of the line.
fn find_text(root: &Path, query: &str, cancel: &AtomicBool) -> Vec<Hit> {
    let mut files = walk(root, cancel);
    files.sort();

    let mut hits = Vec::new();

    for path in files {
        if cancel.load(Ordering::Relaxed) {
            break;
        }

        if !fs::metadata(&path).is_ok_and(|data| data.len() <= MAX_BYTES) {
            continue;
        }

        let Ok(code) = fs::read_to_string(&path) else {
            continue;
        };

        if code.contains('\0') {
            continue;
        }

        let name = relative(root, &path);

        for (index, line) in code.lines().enumerate() {
            if line.to_lowercase().contains(query) {
                let text: String = line.trim().chars().take(120).collect();

                hits.push(Hit {
                    path: path.clone(),
                    line: Some(index),
                    label: format!("{name}:{} {text}", index + 1),
                });

                if hits.len() >= MAX_HITS {
                    return hits;
                }
            }
        }
    }

    hits
}
