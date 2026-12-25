use std::io::{self, Stdout};

use crossterm::{
    execute,
    terminal::{
        enable_raw_mode,
        disable_raw_mode,
        EnterAlternateScreen,
        LeaveAlternateScreen,
    },
};

use ratatui::{
    backend::CrosstermBackend,
    Terminal as RatatuiTerminal,
};

pub struct Terminal {
    terminal: RatatuiTerminal<CrosstermBackend<Stdout>>,
}

impl Terminal {
    pub fn init() -> io::Result<Self> {
        enable_raw_mode()?;

        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen)?;

        let backend = CrosstermBackend::new(stdout);
        let terminal = RatatuiTerminal::new(backend)?;

        Ok(Self { terminal })
    }

    pub fn _restore(&mut self) -> io::Result<()> {
        disable_raw_mode()?;
        execute!(
            self.terminal.backend_mut(),
            LeaveAlternateScreen
        )?;

        self.terminal.show_cursor()?;

        Ok(())
    }

    pub fn draw<F>(&mut self, render_callback: F) -> io::Result<()>
    where F: FnOnce(&mut ratatui::Frame),
    {
        self.terminal.draw(render_callback)?;
        Ok(())
    }

    pub fn suspend<T>(&mut self, action: impl FnOnce() -> T) -> io::Result<T> {
        self._restore()?;
        let result = action();

        enable_raw_mode()?;
        execute!(self.terminal.backend_mut(), EnterAlternateScreen)?;
        self.terminal.clear()?;

        Ok(result)
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = disable_raw_mode();

        let _ = execute!(
            self.terminal.backend_mut(),
            LeaveAlternateScreen
        );

        let _ = self.terminal.show_cursor();
    }
}