use int_to_c_enum::TryFromInt;
use std::collections::HashMap;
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
    Generics = 9
}

pub struct App {
    section: MenuItem,
    is_running: bool,
    sections: HashMap<MenuItem, SectionRunner>,
}

impl App {
    pub fn new() -> Self {
    let sections: HashMap<MenuItem, SectionRunner> = HashMap::from([
        (MenuItem::Introduction, 
            crate::boots::intro::run as SectionRunner),
        (MenuItem::ControlFlow, 
            crate::boots::control_flow::run as SectionRunner),
        (MenuItem::Functions, 
            crate::boots::functions::run as SectionRunner),
        (MenuItem::Ownership, 
            crate::boots::ownership::run as SectionRunner),
        (MenuItem::Structs, 
            crate::boots::structs::run as SectionRunner),
        (MenuItem::Enums, 
            crate::boots::enums::run as SectionRunner),
        (MenuItem::Collections, 
            crate::boots::collections::run as SectionRunner),
        (MenuItem::ErrorHandling, 
            crate::boots::error_handling::run as SectionRunner),
        (MenuItem::Generics, 
            crate::boots::generics::run as SectionRunner),
    ]);

    Self {
        section: MenuItem::Introduction,
        is_running: true,
        sections,
    }
}

    pub fn run(&mut self) {
        while self.is_running {
            self.execute_section();
        }
    }

    fn execute_section(&mut self) {
    if let Some(runner) = self.sections.get(&self.section) {
        runner();
    }
}

    pub fn next(&mut self) {
        let current: u32 = self.section as u32;
        let next: u32 = (current % 9) + 1;
        self.section = MenuItem::try_from(next).unwrap();
    }

    pub fn previous(&mut self) {
        let current: u32 = self.section as u32;
        let previous: u32 = if current == 1 { 9 } else { current - 1 };
        self.section = MenuItem::try_from(previous).unwrap();
    }

    pub fn _stop(&mut self) {
        self.is_running = false
    }
}