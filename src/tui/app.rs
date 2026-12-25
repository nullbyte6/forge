use std::{path::{Path, PathBuf}, time::{Duration, Instant}};

use ratatui::{layout::{Constraint, Direction, Layout, Rect}, style::{Color, Style}};
use time::OffsetDateTime;
use time::macros::format_description;

use crate::tui::editor;
use crate::tui::explorer::Explorer;
use crate::tui::help::Help;
use crate::tui::output::Output;
use crate::tui::prompt::{Change, Prompt, Reply};
use crate::tui::search::{Kind, Search};
use crate::tui::source::Source;

use super::terminal::Terminal;

use crossterm::event::{
    self,
    Event,
    KeyCode,
    KeyEvent,
    KeyEventKind,
    KeyModifiers
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Panel {
    Explorer,
    Source,
    Output,
}

const SYNC_EVERY: Duration = Duration::from_secs(1);

pub struct App {
    explorer: Explorer,
    is_running: bool,
    terminal: Terminal,
    source: Source,
    output: Output,
    search: Option<Search>,
    prompt: Option<Prompt>,
    help: Option<Help>,
    focus: Panel
}

impl App {
    pub fn new(root: &Path) -> std::io::Result<Self> {
        let explorer = Explorer::new(root)?;
        let terminal = Terminal::init()?;

        let mut app = Self {
            explorer,
            is_running: true,
            terminal,
            source: Source::new(),
            output: Output::default(),
            search: None,
            prompt: None,
            help: None,
            focus: Panel::Explorer
        };

        app.preview();

        Ok(app)
    }

    pub fn run(&mut self) -> std::io::Result<()> {
        let mut synced = Instant::now();

        while self.is_running {
            if synced.elapsed() >= SYNC_EVERY {
                self.sync();
                synced = Instant::now();
            }

            self.output.poll();

            if let Some(search) = &mut self.search {
                search.poll();
            }

            let focus = self.focus;
            let search = &mut self.search;
            let explorer = &mut self.explorer;
            let source = &mut self.source;
            let output = &self.output;
            let prompt = &self.prompt;
            let help = &mut self.help;
            let border = |panel: Panel| {
                if panel == focus {
                    Style::default().fg(Color::LightGreen).bold()
                } else {
                    Style::default()
                }
            };
            self.terminal.draw(|frame| {
                let area: Rect = frame.area();
                let now: OffsetDateTime = OffsetDateTime::now_local().unwrap();
                let format = format_description!(
                    "1.[year repr:last_two].[month]"
                );
                let version: String = now.format(&format).unwrap();

                let layout = Layout::default()
                    .direction(Direction::Horizontal)
                    .constraints([
                        Constraint::Ratio(1, 3),
                        Constraint::Ratio(1, 3),
                        Constraint::Ratio(1, 3)
                    ])
                    .split(area);

                let title = format!(" FORGE {} - {} ", version, explorer.name());

                match search {
                    Some(search) => {
                        search.render(layout[0], frame.buffer_mut(), border(Panel::Explorer));
                    }
                    None => {
                        explorer.render(layout[0], frame.buffer_mut(), border(Panel::Explorer), title);
                    }
                }
                source.render(layout[1], frame.buffer_mut(), border(Panel::Source));
                output.render(layout[2], frame.buffer_mut(), border(Panel::Output), focus == Panel::Output);

                if let Some(prompt) = prompt {
                    prompt.render(area, frame.buffer_mut());
                }

                if let Some(help) = help {
                    help.render(area, frame.buffer_mut());
                }
            })?;

            if event::poll(Duration::from_millis(250))? {
                if let Event::Key(key) = event::read()? {
                    if key.kind != KeyEventKind::Press {
                        continue;
                    }

                    self.handle_key(key);
                }
            }
        }

        Ok(())
    }

    fn handle_key(&mut self, key: KeyEvent) {
        let code = key.code;
        let shift = key.modifiers.contains(KeyModifiers::SHIFT);

        if let Some(help) = &mut self.help {
            if !help.handle(code) {
                self.help = None;
            }

            return;
        }

        if self.prompt.is_some() {
            return self.handle_prompt_key(key);
        }

        if self.output.is_confirming() {
            match code {
                KeyCode::Enter => return self.confirm_run(),
                KeyCode::Char('q' | 'Q') => return self.output.discard(),
                _ => self.output.discard(),
            }
        }

        if self.search.is_some() {
            return self.handle_search_key(code);
        }

        if self.focus == Panel::Output && self.output.is_running() && self.handle_input_key(key) {
            return;
        }

        match (self.focus, code) {
            (_, KeyCode::Char('k' | 'K')) => self.help = Some(Help::default()),
            (_, KeyCode::Char('f')) => self.open_search(Kind::Files),
            (_, KeyCode::Char('/')) => self.open_search(Kind::Content),
            (Panel::Source, KeyCode::Left) if shift => self.source.scroll_left(),
            (Panel::Source, KeyCode::Right) if shift => self.source.scroll_right(),
            (_, KeyCode::Char('e' | 'E')) => self.edit(),
            (_, KeyCode::Char('n' | 'N')) => self.open_prompt(Prompt::create(self.explorer.selected_dir())),
            (_, KeyCode::Left) => self.move_focus(2),
            (_, KeyCode::Right) => self.move_focus(1),
            (_, KeyCode::Char('q' | 'Q')) if self.source.is_reading() => self.source.set_reading(false),
            (_, KeyCode::Char('q' | 'Q')) => self.stop(),
            (_, KeyCode::Char('d' | 'D')) => {
                if let Some(path) = self.shown_file() {
                    self.open_prompt(Prompt::delete(path));
                }
            }
            (_, KeyCode::Char('R')) => {
                if let Some(path) = self.shown_file() {
                    self.open_prompt(Prompt::rename(path));
                }
            }
            (_, KeyCode::Char('r')) => {
                if let Some(path) = self.explorer.selected_file() {
                    self.output.prepare(path);
                }
            }
            (_, KeyCode::Char('x')) => self.output.cancel(),
            (Panel::Explorer, KeyCode::Down) => {
                self.explorer.next();
                self.preview();
            }
            (Panel::Explorer, KeyCode::Up) => {
                self.explorer.previous();
                self.preview();
            }
            (Panel::Explorer, KeyCode::Backspace) => self.explorer.select_parent(),
            (Panel::Explorer, KeyCode::Enter) => {
                if self.explorer.selected_file().is_some() {
                    self.focus = Panel::Source;
                    self.source.set_reading(true);
                } else {
                    self.explorer.toggle();
                }
            }
            (Panel::Source, KeyCode::Enter) => self.source.set_reading(true),
            (Panel::Source, KeyCode::Down) if self.source.is_reading() => self.source.line_down(),
            (Panel::Source, KeyCode::Up) if self.source.is_reading() => self.source.line_up(),
            _ => {}
        }
    }

    fn confirm_run(&mut self) {
        self.source.set_reading(false);
        self.focus = Panel::Output;
        self.output.confirm();
    }

    fn handle_input_key(&mut self, key: KeyEvent) -> bool {
        let control = key.modifiers.contains(KeyModifiers::CONTROL)
            && !key.modifiers.contains(KeyModifiers::ALT);

        match key.code {
            KeyCode::Left | KeyCode::Right => return false,
            KeyCode::Esc => self.output.cancel(),
            KeyCode::Char('c') if control => self.output.cancel(),
            KeyCode::Char('d' | 'z') if control => self.output.close_input(),
            KeyCode::Char(c) if !control => self.output.push(c),
            KeyCode::Backspace => self.output.pop(),
            KeyCode::Enter => self.output.submit(),
            _ => {}
        }

        true
    }

    fn open_search(&mut self, kind: Kind) {
        self.source.set_reading(false);
        self.focus = Panel::Explorer;
        self.search = Some(Search::new(kind, self.explorer.root()));
    }

    fn handle_search_key(&mut self, code: KeyCode) {
        let Some(search) = &mut self.search else {
            return;
        };

        match code {
            KeyCode::Down => search.next(),
            KeyCode::Up => search.previous(),
            KeyCode::Enter => {
                if let Some(hit) = search.submit() {
                    self.search = None;
                    self.explorer.reveal(&hit.path);
                    self.source.load(&hit.path);
                    self.source.go_to(hit.line.unwrap_or(0));
                    self.focus = Panel::Source;
                }
            }
            KeyCode::Esc if search.is_typing() => self.search = None,
            KeyCode::Backspace if search.is_typing() => search.pop(),
            KeyCode::Char(c) if search.is_typing() => search.push(c),
            KeyCode::Char('q' | 'Q') => self.search = None,
            KeyCode::Char('/') => search.edit_query(),
            KeyCode::Char('k' | 'K') => self.help = Some(Help::default()),
            _ => {}
        }
    }

    fn open_prompt(&mut self, prompt: Prompt) {
        self.source.set_reading(false);
        self.prompt = Some(prompt);
    }

    fn handle_prompt_key(&mut self, key: KeyEvent) {
        let Some(prompt) = &mut self.prompt else {
            return;
        };

        match prompt.handle(key) {
            Reply::Open => {}
            Reply::Closed => self.prompt = None,
            Reply::Done(change) => {
                self.prompt = None;
                self.apply(change);
            }
        }
    }

    fn apply(&mut self, change: Change) {
        match change {
            Change::Created(path) => {
                self.explorer.reveal(&path);
                self.focus = Panel::Explorer;
                self.preview();
            }
            Change::Removed(path) => {
                if self.is_shown(&path) {
                    self.source.clear();
                }

                self.explorer.sync();
                self.focus = Panel::Explorer;
                self.preview();
            }
            Change::Renamed(from, to) => {
                if self.is_shown(&from) {
                    self.source.load(&to);
                }

                self.explorer.reveal(&to);
                self.preview();
            }
        }
    }

    fn is_shown(&self, path: &Path) -> bool {
        self.source.path().is_some_and(|shown| Path::new(shown) == path)
    }

    fn shown_file(&self) -> Option<PathBuf> {
        let shown = match self.focus {
            Panel::Source => self.source.path().map(Path::new),
            _ => self.explorer.selected_file(),
        };

        shown.map(Path::to_path_buf)
    }

    fn edit(&mut self) {
        let Some(path) = self.shown_file() else {
            return;
        };

        if !editor::is_text(&path) {
            self.output.message("editor", "[error] not a text or code file".to_owned());
            return;
        }

        let error = match self.terminal.suspend(|| editor::open(&path)) {
            Ok(Ok(status)) if status.success() => None,
            Ok(Ok(status)) => Some(format!("[error] editor ended with {status}")),
            Ok(Err(error)) | Err(error) => Some(format!("[error] could not open editor: {error}")),
        };

        if let Some(error) = error {
            self.output.message("editor", error);
        }

        self.source.load(&path);
    }

    fn move_focus(&mut self, steps: usize) {
        const PANELS: [Panel; 3] = [Panel::Explorer, Panel::Source, Panel::Output];

        self.source.set_reading(false);
        self.focus = PANELS[(self.focus as usize + steps) % PANELS.len()];
    }

    fn sync(&mut self) {
        let selected = self.explorer.selected_file().map(Path::to_path_buf);
        let gone = self.source.path().is_some_and(|path| !Path::new(path).exists());

        self.explorer.sync();

        if gone {
            self.source.clear();
        }

        if gone || self.explorer.selected_file() != selected.as_deref() {
            self.preview();
        }

        self.source.sync();
    }

    fn preview(&mut self) {
        if let Some(path) = self.explorer.selected_file() {
            self.source.load(path);
        }
    }

    pub fn stop(&mut self) {
        self.is_running = false;
    }
}
