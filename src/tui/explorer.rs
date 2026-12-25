use std::{
    collections::HashSet,
    fs, io,
    path::{Path, PathBuf},
};

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    widgets::{Block, HighlightSpacing, List, ListItem, ListState, StatefulWidget},
};

const HIDDEN: [&str; 2] = [".git", "target"];

struct Entry {
    path: PathBuf,
    depth: usize,
    is_dir: bool,
}

pub struct Explorer {
    root: PathBuf,
    expanded: HashSet<PathBuf>,
    entries: Vec<Entry>,
    state: ListState,
}

impl Explorer {
    pub fn new(root: &Path) -> io::Result<Self> {
        let root = std::path::absolute(root)?;
        fs::read_dir(&root)?;

        let mut explorer = Self {
            root,
            expanded: HashSet::new(),
            entries: Vec::new(),
            state: ListState::default(),
        };

        explorer.refresh();
        explorer
            .state
            .select((!explorer.entries.is_empty()).then_some(0));

        Ok(explorer)
    }

    pub fn name(&self) -> String {
        self.root
            .file_name()
            .unwrap_or(self.root.as_os_str())
            .to_string_lossy()
            .into_owned()
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn reveal(&mut self, path: &Path) {
        for dir in path.ancestors().skip(1).take_while(|dir| *dir != self.root) {
            self.expanded.insert(dir.to_path_buf());
        }

        self.refresh();

        if let Some(index) = self.entries.iter().position(|entry| entry.path == path) {
            self.state.select(Some(index));
        }
    }

    pub fn sync(&mut self) {
        let index = self.state.selected().unwrap_or(0);
        let path = self.selected().map(|entry| entry.path.clone());

        self.refresh();

        let found = self
            .entries
            .iter()
            .position(|entry| Some(&entry.path) == path.as_ref());
        let last = self.entries.len().checked_sub(1);

        self.state.select(found.or(last.map(|last| index.min(last))));
    }

    pub fn selected_file(&self) -> Option<&Path> {
        self.selected()
            .filter(|entry| !entry.is_dir)
            .map(|entry| entry.path.as_path())
    }

    pub fn selected_dir(&self) -> PathBuf {
        match self.selected() {
            Some(entry) if entry.is_dir => entry.path.clone(),
            Some(entry) => entry.path.parent().unwrap_or(&self.root).to_path_buf(),
            None => self.root.clone(),
        }
    }

    pub fn next(&mut self) {
        self.move_by(1);
    }

    pub fn previous(&mut self) {
        self.move_by(self.entries.len().saturating_sub(1));
    }

    pub fn toggle(&mut self) {
        let Some(path) = self
            .selected()
            .filter(|entry| entry.is_dir)
            .map(|entry| entry.path.clone())
        else {
            return;
        };

        if !self.expanded.remove(&path) {
            self.expanded.insert(path.clone());
        }

        self.refresh();
        let index = self.entries.iter().position(|entry| entry.path == path);
        self.state.select(index);
    }

    pub fn select_parent(&mut self) {
        let Some(parent) = self.selected().and_then(|entry| entry.path.parent()) else {
            return;
        };

        if let Some(index) = self.entries.iter().position(|entry| entry.path == parent) {
            self.state.select(Some(index));
        }
    }

    pub fn render(&mut self, area: Rect, buf: &mut Buffer, border: Style, title: String) {
        let items: Vec<ListItem> = self
            .entries
            .iter()
            .map(|entry| {
                let marker = match (entry.is_dir, self.expanded.contains(&entry.path)) {
                    (true, true) => "▾ ",
                    (true, false) => "▸ ",
                    (false, _) => "  ",
                };
                let name = entry.path.file_name().unwrap_or_default().to_string_lossy();

                ListItem::new(format!("{}{marker}{name}", "  ".repeat(entry.depth)))
            })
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
            .block(Block::bordered().border_style(border).title(title));

        StatefulWidget::render(list, area, buf, &mut self.state);
    }

    fn selected(&self) -> Option<&Entry> {
        self.state.selected().and_then(|index| self.entries.get(index))
    }

    fn move_by(&mut self, steps: usize) {
        if let Some(index) = self.state.selected() {
            self.state.select(Some((index + steps) % self.entries.len()));
        }
    }

    fn refresh(&mut self) {
        let mut entries = Vec::new();
        self.read(&self.root, 0, &mut entries);
        self.entries = entries;
    }

    fn read(&self, dir: &Path, depth: usize, entries: &mut Vec<Entry>) {
        let Ok(children) = fs::read_dir(dir) else {
            return;
        };

        let mut children: Vec<(bool, String, PathBuf)> = children
            .flatten()
            .map(|child| {
                let path = child.path();
                let name = child.file_name().to_string_lossy().into_owned();
                (path.is_dir(), name, path)
            })
            .filter(|(is_dir, name, _)| !(*is_dir && HIDDEN.contains(&name.as_str())))
            .collect();

        children.sort_by_cached_key(|(is_dir, name, _)| (!is_dir, name.to_lowercase()));

        for (is_dir, _, path) in children {
            let open = is_dir && self.expanded.contains(&path);

            entries.push(Entry {
                path: path.clone(),
                depth,
                is_dir,
            });

            if open {
                self.read(&path, depth + 1, entries);
            }
        }
    }
}
