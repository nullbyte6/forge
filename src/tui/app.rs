use std::{io::{Error, ErrorKind}, time::Duration};

use ratatui::{layout::{Constraint, Direction, Layout, Rect}, style::{Color, Style}, widgets::{Block, List, ListItem, ListState, HighlightSpacing}};
use time::OffsetDateTime;
use time::macros::format_description;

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
    pub runner: SectionRunner,
}

macro_rules! define_menu {
    (
        $(
            $variant:ident => ($label:literal, $runner:path)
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
                            runner: $runner,
                        }
                    ),+
                ]
            }
        }
    };
}

define_menu! {
    Introduction => ("Introduction", 
    crate::boots::intro::run),

    ControlFlow => ("Control Flow and Loops", 
    crate::boots::control_flow::run),

    Functions => ("Functions", 
    crate::boots::functions::run),

    Ownership => ("Ownership and Borrowing", 
    crate::boots::ownership::run),

    Structs => ("Structs and Implementations", 
    crate::boots::structs::run),

    Enums => ("Enums", 
    crate::boots::enums::run),

    Collections => ("Collections and Iterators", crate::boots::collections::run),

    ErrorHandling => ("Error Handling", 
    crate::boots::error_handling::run),

    Generics => ("Generic Traits", 
    crate::boots::generics::run),
}

pub struct App {
    list_state: ListState,
    is_running: bool,
    terminal: Terminal,
    source: Source
}

impl App {
    pub fn new() -> std::io::Result<Self> {
        let terminal = Terminal::init()?;

        let mut list_state = ListState::default();
        list_state.select(Some(0));

        let mut source = Source::new(String::new());
        source.load("src/main.rs").map_err(|error| {
            Error::new(ErrorKind::Other, error.to_string())
        })?;

        Ok(Self {
            list_state,
            is_running: true,
            terminal,
            source
        })
    }

    pub fn run(&mut self) -> std::io::Result<()> {
        while self.is_running {

            let items: Vec<ListItem> = MenuItem::entries()
                .iter()
                .map(|entry: &MenuEntry| ListItem::new(entry.label))
                .collect();

            let list_state = &mut self.list_state;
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
                        .title(format!(" FORGE {} - A Rust learning experience ", version))), layout[0], list_state,);
                
                self.source.render(layout[1], frame.buffer_mut());

                frame.render_widget(Block::bordered()
                .title(" OUTPUT "), layout[2]);

            })?;

            if event::poll(Duration::from_millis(250))? {
                if let Event::Key(key) = event::read()? {
                    if key.kind != KeyEventKind::Press {
                        continue;
                    }

                    match key.code {
                        KeyCode::Down => self.next(),
                        KeyCode::Up => self.previous(),
                        KeyCode::Enter => {
                            if let Some(index) = self.list_state.selected() {
                                if let Some(entry) = MenuItem::entries().get(index) {
                                    (entry.runner)();
                                }
                            }
                        }
                        KeyCode::Esc => self.stop(),
                        _ => {}
                    }
                }
            }
        }

        Ok(())
    }

    pub fn next(&mut self) {
        let len: usize = MenuItem::entries().len();

        let next: usize = match self.list_state.selected() {
            Some(index) if index + 1 < len => index + 1, 
            _ => 0,
        };

        self.list_state.select(Some(next));
    }

    pub fn previous(&mut self) {
        let len = MenuItem::entries().len();

        let previous: usize = match self.list_state.selected() {
            Some(0) | None => len - 1,
            Some(index) => index - 1,
        };

        self.list_state.select(Some(previous));
    }

    pub fn stop(&mut self) {
        self.is_running = false;
    }
}
