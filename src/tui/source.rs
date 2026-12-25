use std::fs::read_to_string;
use std::io::Result;

pub struct Source { 
    code: String
}

impl Source {
    pub fn new(code: String) -> Self {
        Self { code }
    }
    
    pub fn load(&mut self, path: &str) -> Result<()> {
        self.code = read_to_string(path)?;
        Ok(())
    }
}