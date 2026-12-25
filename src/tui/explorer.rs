//! File tree panel.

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

/// Folders that are never listed, because their contents are not meant to be edited by hand.
const HIDDEN: [&str; 2] = [".git", "target"];

/// One visible row of the tree.
struct Entry {
    /// Absolute path of the file or folder.
    path: PathBuf,
    /// Nesting level below the root, used for the indentation.
    depth: usize,
    /// Whether it is a folder.
    is_dir: bool,
}

/// File tree of a folder, stored as a flat list that contains only the visible rows.
pub struct Explorer {
    /// Absolute path of the open folder.
    root: PathBuf,
    /// Folders that are open. A folder stays here even while its parent is collapsed, so it is
    /// still open when the parent is expanded again.
    expanded: HashSet<PathBuf>,
    /// Visible rows, from top to bottom.
    entries: Vec<Entry>,
    /// Selected row and scroll position of the list.
    state: ListState,
}

/// Navigation, reading and drawing of the tree.
impl Explorer {
    /// Opens `root` with every folder collapsed and the first row selected.
    ///
    /// # Errors
    ///
    /// Returns an error if the path is invalid or the folder cannot be read.
    pub fn new(root: &Path) -> io::Result<Self> {
        let root = std::path::absolute(root)?;
        // Only checks that the folder is readable; `refresh` ignores such errors.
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

    /// Returns the name of the open folder, or the full path if it has none, as with `C:\`.
    pub fn name(&self) -> String {
        self.root
            .file_name()
            .unwrap_or(self.root.as_os_str())
            .to_string_lossy()
            .into_owned()
    }

    /// Returns the absolute path of the open folder.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Expands every folder that contains `path`, reads the tree again and selects it. The
    /// selection does not change if the path is not in the tree.
    pub fn reveal(&mut self, path: &Path) {
        for dir in path.ancestors().skip(1).take_while(|dir| *dir != self.root) {
            self.expanded.insert(dir.to_path_buf());
        }

        self.refresh();

        if let Some(index) = self.entries.iter().position(|entry| entry.path == path) {
            self.state.select(Some(index));
        }
    }

    /// Reads the tree again, keeping the same path selected.
    ///
    /// If that path is gone, the row that now holds its position is selected, or the last one if
    /// the list has become shorter. Nothing is selected if the tree is empty.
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

    /// Returns the selected path only if it is a file.
    pub fn selected_file(&self) -> Option<&Path> {
        self.selected()
            .filter(|entry| !entry.is_dir)
            .map(|entry| entry.path.as_path())
    }

    /// Returns the folder where a new file should be created: the selected folder, the one that
    /// contains the selected file, or the root if nothing is selected.
    pub fn selected_dir(&self) -> PathBuf {
        match self.selected() {
            Some(entry) if entry.is_dir => entry.path.clone(),
            Some(entry) => entry.path.parent().unwrap_or(&self.root).to_path_buf(),
            None => self.root.clone(),
        }
    }

    /// Selects the next row, going back to the first after the last.
    pub fn next(&mut self) {
        self.move_by(1);
    }

    /// Selects the previous row, going to the last from the first. Moving forward by one less than
    /// the number of rows is the same as moving back by one, and avoids negative numbers.
    pub fn previous(&mut self) {
        self.move_by(self.entries.len().saturating_sub(1));
    }

    /// Expands or collapses the selected folder and keeps it selected. Does nothing on a file.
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

    /// Selects the folder that contains the current row. Does nothing on the top level, because the
    /// root is not a row.
    pub fn select_parent(&mut self) {
        let Some(parent) = self.selected().and_then(|entry| entry.path.parent()) else {
            return;
        };

        if let Some(index) = self.entries.iter().position(|entry| entry.path == parent) {
            self.state.select(Some(index));
        }
    }

    /// Draws the tree inside a box with the given border style and title. Folders have an arrow
    /// that shows whether they are open.
    ///
    /// Needs `&mut self` because the list adjusts its scroll to keep the selected row visible.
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

    /// Returns the selected row, if there is one.
    fn selected(&self) -> Option<&Entry> {
        self.state.selected().and_then(|index| self.entries.get(index))
    }

    /// Moves the selection `steps` rows down, wrapping around at the end.
    fn move_by(&mut self, steps: usize) {
        if let Some(index) = self.state.selected() {
            self.state.select(Some((index + steps) % self.entries.len()));
        }
    }

    /// Rebuilds the visible rows from the disk. Does not change the selection.
    fn refresh(&mut self) {
        let mut entries = Vec::new();
        self.read(&self.root, 0, &mut entries);
        self.entries = entries;
    }

    /// Adds the contents of `dir` to `entries`, and recursively those of the folders that are
    /// expanded.
    ///
    /// Folders go before files, and both are sorted by name ignoring case. Folders that cannot be
    /// read appear empty.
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
