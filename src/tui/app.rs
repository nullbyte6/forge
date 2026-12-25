//! Application state, key handling and the three panel layout.

use std::{io::{Error, ErrorKind}, time::Duration};

use ratatui::{layout::{Constraint, Direction, Layout, Rect}, style::{Color, Style}, widgets::{Block, List, ListItem, ListState, HighlightSpacing}};
use time::OffsetDateTime;
use time::macros::format_description;

use crate::tui::output::Output;
use crate::tui::source::Source;

use super::terminal::Terminal;

use crossterm::event::{
    self,
    Event,
    KeyCode,
    KeyEventKind
};

type SectionRunner = fn();

pub struct MenuEntry {
    pub _item: MenuItem,
    pub label: &'static str,
    pub _runner: SectionRunner,
    pub source: &'static str
}

macro_rules! define_menu {
    (
        $(
            $variant:ident => ($label:literal, $runner:path, $source:literal)
        ),+ $(,)?
    ) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum MenuItem {
            $($variant),+
        }

        impl MenuItem {
            pub fn _label(&self) -> &'static str {
                match self {
                    $(Self::$variant => $label),+
                }
            }

            pub fn entries() -> &'static [MenuEntry] {
                &[
                    $(
                        MenuEntry {
                            _item: Self::$variant,
                            label: $label,
                            _runner: $runner,
                            source: $source,
                        }
                    ),+
                ]
            }
        }
    };
}

define_menu! {
    Introduction => ("Introduction", 
    crate::boots::intro::run, "src/boots/intro.rs"),

    ControlFlow => ("Control Flow and Loops", 
    crate::boots::control_flow::run, "src/boots/control_flow.rs"),

    Functions => ("Functions", 
    crate::boots::functions::run, "src/boots/functions.rs"),

    Ownership => ("Ownership and Borrowing", 
    crate::boots::ownership::run, "src/boots/ownership.rs"),

    Structs => ("Structs and Implementations", 
    crate::boots::structs::run, "src/boots/structs.rs"),

    Enums => ("Enums", 
    crate::boots::enums::run, "src/boots/enums.rs"),

    Collections => ("Collections and Iterators", crate::boots::collections::run, "src/boots/collections.rs"),

    ErrorHandling => ("Error Handling", 
    crate::boots::error_handling::run, "src/boots/error_handling.rs"),

    Generics => ("Generic Traits", 
    crate::boots::generics::run, "src/boots/generics.rs"),
}

/// Panel that receives the keyboard, declared left to right.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Panel {
    Menu,
    Source,
    Output,
}

pub struct App {
    list_state: ListState,
    is_running: bool,
    terminal: Terminal,
    source: Source,
    output: Output,
    focus: Panel
}

impl App {
    pub fn new() -> std::io::Result<Self> {
        println!("Working directory: {:?}", std::env::current_dir());
        println!("Source exists: {}", std::path::Path::new("src/boots/intro.rs").exists());
        
        let terminal = Terminal::init()?;

        let mut list_state = ListState::default();
        list_state.select(Some(0));

        let mut source = Source::new(String::new());
        let index = list_state.selected().unwrap();
        let entry = &MenuItem::entries()[index];

        source.load(entry.source).map_err(|error| {
            Error::new(ErrorKind::Other, error.to_string())
        })?;

        Ok(Self {
            list_state,
            is_running: true,
            terminal,
            source,
            output: Output::default(),
            focus: Panel::Menu
        })
    }

    pub fn run(&mut self) -> std::io::Result<()> {
        while self.is_running {

            let items: Vec<ListItem> = MenuItem::entries()
                .iter()
                .map(|entry: &MenuEntry| ListItem::new(entry.label))
                .collect();

            self.output.poll();

            let focus = self.focus;
            let list_state = &mut self.list_state;
            let source = &mut self.source;
            let output = &self.output;
            // The focused panel gets a coloured border.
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
                    "[year repr:last_two].[month]"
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
                
                frame.render_stateful_widget(List::new(items)
                        .highlight_style(
                            Style::default()
                                .fg(Color::Black)
                                .bg(Color::LightGreen)
                                .bold())
                        .highlight_spacing(HighlightSpacing::Always)
                        .highlight_symbol("> ")
                        .block(Block::bordered()
                        .border_style(border(Panel::Menu))
                        .title(format!(" FORGE {} - A Rust learning experience ", version))), layout[0], list_state,);
                
                source.render(layout[1], frame.buffer_mut(), border(Panel::Source));
                output.render(layout[2], frame.buffer_mut(), border(Panel::Output));

            })?;

            if event::poll(Duration::from_millis(250))? {
                if let Event::Key(key) = event::read()? {
                    if key.kind != KeyEventKind::Press {
                        continue;
                    }

                    self.handle_key(key.code);
                }
            }
        }

        Ok(())
    }

    /// Left/Right change panel; the other keys depend on the focused one.
    fn handle_key(&mut self, code: KeyCode) {
        match (self.focus, code) {
            (_, KeyCode::Left) => self.move_focus(2),
            (_, KeyCode::Right) => self.move_focus(1),
            // Esc leaves reading mode first; otherwise it quits.
            (_, KeyCode::Esc) if self.source.is_reading() => self.source.set_reading(false),
            (_, KeyCode::Esc) => self.stop(),
            (Panel::Menu, KeyCode::Down) => self.next(),
            (Panel::Menu, KeyCode::Up) => self.previous(),
            (Panel::Menu, KeyCode::Enter) => {
                if let Some(path) = self.source.path() {
                    self.output.run(path);
                }
            }
            (Panel::Source, KeyCode::Enter) => self.source.set_reading(true),
            (Panel::Source, KeyCode::Down) if self.source.is_reading() => self.source.line_down(),
            (Panel::Source, KeyCode::Up) if self.source.is_reading() => self.source.line_up(),
            _ => {}
        }
    }

    /// Moves focus `steps` panels to the right, wrapping around.
    fn move_focus(&mut self, steps: usize) {
        const PANELS: [Panel; 3] = [Panel::Menu, Panel::Source, Panel::Output];

        self.source.set_reading(false);
        self.focus = PANELS[(self.focus as usize + steps) % PANELS.len()];
    }

    pub fn next(&mut self) {
        let len: usize = MenuItem::entries().len();

        let next: usize = match self.list_state.selected() {
            Some(index) if index + 1 < len => index + 1, 
            _ => 0,
        };

        self.list_state.select(Some(next));
        let _ = self.update_source();
    }

    pub fn previous(&mut self) {
        let len = MenuItem::entries().len();

        let previous: usize = match self.list_state.selected() {
            Some(0) | None => len - 1,
            Some(index) => index - 1,
        };

        self.list_state.select(Some(previous));
        let _ = self.update_source();
    }

    fn update_source(&mut self) -> std::io::Result<()> {
        let index = self.list_state.selected().unwrap_or(0);

        let entry = MenuItem::entries()
            .get(index)
            .ok_or_else(|| Error::other("Menu entry not found"))?;

        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(entry.source);

        self.source.load(path.to_str().unwrap()).map_err(|error| {
            Error::other(error.to_string())
        })?;

        Ok(())
    }

    pub fn stop(&mut self) {
        self.is_running = false;
    }
}
