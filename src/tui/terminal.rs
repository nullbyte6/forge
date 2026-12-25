//! Setup, drawing and cleanup of the terminal.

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

/// Wrapper around the Ratatui terminal that guarantees the user's terminal is restored when it is
/// dropped.
pub struct Terminal {
    /// Ratatui terminal that draws to standard output through Crossterm.
    terminal: RatatuiTerminal<CrosstermBackend<Stdout>>,
}

/// Lifecycle and drawing of the terminal.
impl Terminal {
    /// Enables raw mode, switches to the alternate screen and creates the Ratatui terminal.
    ///
    /// Raw mode delivers each key immediately and without echo. The alternate screen keeps the
    /// previous contents of the user's terminal intact.
    ///
    /// # Errors
    ///
    /// Returns an error if any of those steps fails.
    pub fn init() -> io::Result<Self> {
        enable_raw_mode()?;

        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen)?;

        let backend = CrosstermBackend::new(stdout);
        let terminal = RatatuiTerminal::new(backend)?;

        Ok(Self { terminal })
    }

    /// Leaves raw mode and the alternate screen and shows the cursor again. Used by `suspend`.
    ///
    /// # Errors
    ///
    /// Returns an error if any of those steps fails, without attempting the remaining ones.
    pub fn _restore(&mut self) -> io::Result<()> {
        disable_raw_mode()?;
        execute!(
            self.terminal.backend_mut(),
            LeaveAlternateScreen
        )?;

        self.terminal.show_cursor()?;

        Ok(())
    }

    /// Draws one frame. The callback receives the frame and renders the widgets into it; Ratatui
    /// then writes only the cells that changed.
    ///
    /// # Errors
    ///
    /// Returns an error if writing to the terminal fails.
    pub fn draw<F>(&mut self, render_callback: F) -> io::Result<()>
    where F: FnOnce(&mut ratatui::Frame),
    {
        self.terminal.draw(render_callback)?;
        Ok(())
    }

    /// Hands the terminal over to `action`, such as an external editor, and takes it back
    /// afterwards.
    ///
    /// Clearing at the end forces a full redraw, since the screen no longer matches what Ratatui
    /// drew last. Returns whatever `action` returns.
    ///
    /// # Errors
    ///
    /// Returns an error if the terminal cannot be released or recovered.
    pub fn suspend<T>(&mut self, action: impl FnOnce() -> T) -> io::Result<T> {
        self._restore()?;
        let result = action();

        enable_raw_mode()?;
        execute!(self.terminal.backend_mut(), EnterAlternateScreen)?;
        self.terminal.clear()?;

        Ok(result)
    }
}

/// Automatic cleanup, which also covers early returns with an error and panics that unwind.
impl Drop for Terminal {
    /// Restores the terminal. Errors are ignored so that every step is attempted, and because
    /// `drop` has no way to report them.
    fn drop(&mut self) {
        let _ = disable_raw_mode();

        let _ = execute!(
            self.terminal.backend_mut(),
            LeaveAlternateScreen
        );

        let _ = self.terminal.show_cursor();
    }
}