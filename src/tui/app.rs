use int_to_c_enum::TryFromInt;
use std::collections::HashMap;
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

#[repr(u32)]
#[derive(TryFromInt, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MenuItem {
    Introduction = 1,
    ControlFlow = 2,
    Functions = 3,
    Ownership = 4,
    Structs = 5,
    Enums = 6,
    Collections = 7,
    ErrorHandling = 8,
    Generics = 9,
}

impl MenuItem {
    pub fn label(&self) -> &'static str {
        match self {
            MenuItem::Introduction => "Introduction",
            MenuItem::ControlFlow => "Control Flow and Loops",
            MenuItem::Functions => "Functions",
            MenuItem::Ownership => "Ownership and Borrowing",
            MenuItem::Structs => "Structs and Implimentations",
            MenuItem::Enums => "Enums and Uses Of",
            MenuItem::Collections => "Collections and Iterators",
            MenuItem::ErrorHandling => "Error Handling",
            MenuItem::Generics => "Generic Traits",
        }
    }
}

pub struct App {
    section: MenuItem,
    is_running: bool,
    _sections: HashMap<MenuItem, SectionRunner>,
    terminal: Terminal,
}

impl App {
    pub fn new() -> std::io::Result<Self> {
        let sections: HashMap<MenuItem, SectionRunner> = HashMap::from([
            (MenuItem::Introduction, crate::boots::intro::run as SectionRunner),
            (MenuItem::ControlFlow, crate::boots::control_flow::run as SectionRunner),
            (MenuItem::Functions, crate::boots::functions::run as SectionRunner),
            (MenuItem::Ownership, crate::boots::ownership::run as SectionRunner),
            (MenuItem::Structs, crate::boots::structs::run as SectionRunner),
            (MenuItem::Enums, crate::boots::enums::run as SectionRunner),
            (MenuItem::Collections, crate::boots::collections::run as SectionRunner),
            (MenuItem::ErrorHandling, crate::boots::error_handling::run as SectionRunner),
            (MenuItem::Generics, crate::boots::generics::run as SectionRunner),
        ]);

        let terminal = Terminal::init()?;

        Ok(Self {
            section: MenuItem::Introduction,
            is_running: true,
            _sections: sections,
            terminal,
        })
    }

    pub fn run(&mut self) -> std::io::Result<()> {
        while self.is_running {
            self.terminal.draw(|
                frame: &mut ratatui::prelude::Frame<'_>| {
                let area: ratatui::prelude::Rect = frame.area();
                
                let now: OffsetDateTime = OffsetDateTime::now_local().unwrap();
                let format = format_description!(
                    "[year repr:last_two].[month]");
                let version = now.format(&format).unwrap();
                
                frame.render_widget(ratatui::widgets::Block::bordered().title(format!(" Forge {} ", version)), area);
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
        let current = self.section as u32;
        let next = (current % 9) + 1;
        self.section = MenuItem::try_from(next).unwrap();
    }

    pub fn previous(&mut self) {
        let current = self.section as u32;
        let previous = if current == 1 { 9 } else { current - 1 };
        self.section = MenuItem::try_from(previous).unwrap();
    }

    pub fn stop(&mut self) {
        self.is_running = false;
    }
}