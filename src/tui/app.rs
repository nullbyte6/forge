use std::time::Duration;

use time::OffsetDateTime;
use time::macros::format_description;

use super::terminal::Terminal;

use crossterm::event::{
    self,
    Event,
    KeyCode,
};

type SectionRunner = fn();

pub struct MenuEntry {
    pub item: MenuItem,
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
            pub fn label(&self) -> &'static str {
                match self {
                    $(Self::$variant => $label),+
                }
            }

            pub fn entries() -> &'static [MenuEntry] {
                &[
                    $(
                        MenuEntry {
                            item: Self::$variant,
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
    section: MenuItem,
    is_running: bool,
    terminal: Terminal,
}

impl App {
    pub fn new() -> std::io::Result<Self> {
        let terminal = Terminal::init()?;

        Ok(Self {
            section: MenuItem::Introduction,
            is_running: true,
            terminal,
        })
    }

    pub fn run(&mut self) -> std::io::Result<()> {
        while self.is_running {
            self.terminal.draw(|frame| {
                let area: ratatui::prelude::Rect = frame.area();

                let now: OffsetDateTime = OffsetDateTime::now_local().unwrap();
                let format = format_description!(
                    "[year repr:last_two].[month]"
                );
                let version: String = now.format(&format).unwrap();

                frame.render_widget(
                    ratatui::widgets::Block::bordered()
                        .title(format!(" Forge {} ", version)),
                    area,
                );
            })?;

            if event::poll(Duration::from_millis(250))? {
                if let Event::Key(key) = event::read()? {
                    match key.code {
                        KeyCode::Right => self.next(),
                        KeyCode::Left => self.previous(),
                        KeyCode::Esc => self.stop(),
                        _ => {}
                    }
                }
            }
        }

        Ok(())
    }

    pub fn next(&mut self) {
        let entries: &[MenuEntry] = MenuItem::entries();

        let current: usize = entries
            .iter()
            .position(|entry: &MenuEntry| entry.item == self.section)
            .unwrap();

        let next = (current + 1) % entries.len();

        self.section = entries[next].item;
    }

    pub fn previous(&mut self) {
        let entries: &[MenuEntry] = MenuItem::entries();

        let current: usize = entries
            .iter()
            .position(|entry: &MenuEntry| entry.item == self.section)
            .unwrap();

        let previous: usize = if current == 0 {
            entries.len() - 1
        } else {
            current - 1
        };

        self.section = entries[previous].item;
    }

    pub fn stop(&mut self) {
        self.is_running = false;
    }
}
