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

const SKIPPED: [&str; 3] = [".git", "target", "node_modules"];
const MAX_FILES: usize = 20_000;
const MAX_HITS: usize = 500;
const MAX_BYTES: u64 = 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Files,
    Content,
}

#[derive(Clone)]
pub struct Hit {
    pub path: PathBuf,
    pub line: Option<usize>,
    label: String,
}

pub struct Search {
    kind: Kind,
    root: PathBuf,
    query: String,
    typing: bool,
    files: Vec<Hit>,
    hits: Vec<Hit>,
    state: ListState,
    pending: Option<Receiver<Vec<Hit>>>,
    cancel: Arc<AtomicBool>,
}

impl Search {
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

    pub fn is_typing(&self) -> bool {
        self.typing
    }

    pub fn edit_query(&mut self) {
        self.typing = true;
    }

    pub fn push(&mut self, c: char) {
        self.query.push(c);
        self.filter();
    }

    pub fn pop(&mut self) {
        self.query.pop();
        self.filter();
    }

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

    pub fn next(&mut self) {
        self.move_by(1);
    }

    pub fn previous(&mut self) {
        self.move_by(self.hits.len().saturating_sub(1));
    }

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

    fn move_by(&mut self, steps: usize) {
        if let Some(index) = self.state.selected() {
            self.state.select(Some((index + steps) % self.hits.len()));
        }
    }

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

impl Drop for Search {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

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

fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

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
