use std::fs::read_to_string;
use std::str::Lines;
use syntect::easy::HighlightLines;
use syntect::highlighting::{Style, Theme, ThemeSet};
use syntect::parsing::{SyntaxReference, SyntaxSet};

pub struct Source { 
    code: String
}

impl Source {
    pub fn new(code: String) -> Self {
        Self { code }
    }
    
    pub fn load(&mut self, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        self.code = read_to_string(path)?;
        Ok(())
    }

    fn highlight(&self) -> std::result::Result<Vec<Vec<(Style, &str)>>, Box<dyn std::error::Error>> {
        let syntax_set: SyntaxSet = SyntaxSet::load_defaults_nonewlines();
        let syntax: &SyntaxReference = syntax_set
            .find_syntax_by_extension("rs")
            .expect("Rust syntax is available");

        let theme: ThemeSet = ThemeSet::load_defaults();
        let default: &Theme = theme
            .themes
            .get("base16-ocean.dark")
            .expect("default theme is available");

        let mut h: HighlightLines<'_> = HighlightLines::new(syntax, default);

        let lines: Lines<'_> = self.code.lines();
        let mut hlines: Vec<Vec<(Style, &str)>> = Vec::new();

        for line in lines {
            let l: Vec<(Style, &str)> = h.highlight_line(line, &syntax_set)?;
            hlines.push(l);
        }

        Ok(hlines)
    }
}