//! Panel that runs files, shows what they print and sends them what the user types.

use std::path::Path;

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    text::Line,
    widgets::{Block, Padding, Paragraph, Widget},
};

use crate::tui::runner::{self, Event, Job, Plan};

/// Maximum size of the log, in bytes. The oldest text is discarded beyond it.
const LIMIT: usize = 64 * 1024;
/// Maximum number of events handled per frame, so that a program that prints nonstop cannot freeze
/// the interface.
const EVENTS_PER_POLL: usize = 256;

/// State of the output panel. A run goes through three stages: awaiting confirmation
/// (`confirming`), running (`job`), and finished, when only the log remains.
#[derive(Default)]
pub struct Output {
    /// Name shown in the title, normally that of the file being run.
    title: String,
    /// Raw bytes printed so far. They are decoded only when drawn, because a chunk may end in the
    /// middle of a character.
    log: Vec<u8>,
    /// Run waiting for the user to accept it.
    confirming: Option<Plan>,
    /// Program currently running.
    job: Option<Job>,
    /// Line being typed for the program, not sent yet.
    typed: String,
}

/// Running programs and drawing their output.
impl Output {
    /// Works out how to run `path` and asks for confirmation, showing the command and the folder.
    /// If the file cannot be run, the reason is shown instead. Does nothing while another program
    /// is running.
    pub fn prepare(&mut self, path: &Path) {
        if self.job.is_some() {
            return;
        }

        self.title = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();

        let message = match runner::plan(path) {
            Ok(plan) => {
                let message = format!(
                    "Command: {}\nIn: {}\n\nEnter to run, q to cancel.",
                    plan.command,
                    plan.dir.display()
                );
                self.confirming = Some(plan);
                message
            }
            Err(error) => format!("[error] {error}"),
        };

        self.log = message.into_bytes();
    }

    /// Replaces the contents of the panel with a message, unless a program is running.
    pub fn message(&mut self, title: &str, text: String) {
        if self.job.is_none() {
            self.title = title.to_owned();
            self.log = text.into_bytes();
        }
    }

    /// Returns whether a run is waiting for confirmation.
    pub fn is_confirming(&self) -> bool {
        self.confirming.is_some()
    }

    /// Starts the run that was waiting for confirmation, with an empty log.
    pub fn confirm(&mut self) {
        if let Some(plan) = self.confirming.take() {
            self.log.clear();
            self.typed.clear();
            self.job = Some(runner::start(plan));
        }
    }

    /// Rejects the run that was waiting for confirmation, if there is one.
    pub fn discard(&mut self) {
        if self.confirming.take().is_some() {
            self.log = b"Not run.".to_vec();
        }
    }

    /// Returns whether a program is running.
    pub fn is_running(&self) -> bool {
        self.job.is_some()
    }

    /// Adds a character to the line being typed.
    pub fn push(&mut self, c: char) {
        self.typed.push(c);
    }

    /// Deletes the last character of the line being typed.
    pub fn pop(&mut self) {
        self.typed.pop();
    }

    /// Sends the typed line to the program, followed by a line break. It is also added to the log,
    /// since the program does not echo its input.
    pub fn submit(&mut self) {
        if let Some(job) = &self.job {
            let line = std::mem::take(&mut self.typed) + "\n";

            self.log.extend_from_slice(line.as_bytes());
            job.send(line.into_bytes());
        }
    }

    /// Closes the input of the program, which then reads an end of file.
    pub fn close_input(&self) {
        if let Some(job) = &self.job {
            job.close_input();
        }
    }

    /// Asks for the program to be stopped. It is still considered running until `poll` receives the
    /// end event.
    pub fn cancel(&mut self) {
        if let Some(job) = &self.job {
            job.cancel();
        }
    }

    /// Collects what the program has printed since the last call, without waiting. Called once per
    /// frame.
    ///
    /// Trims the log to `LIMIT` and forgets the job once it has finished.
    pub fn poll(&mut self) {
        let Some(job) = &self.job else {
            return;
        };

        let mut done = false;

        for event in job.events.try_iter().take(EVENTS_PER_POLL) {
            match event {
                Event::Data(data) => self.log.extend(data),
                Event::Done => done = true,
            }
        }

        let excess = self.log.len().saturating_sub(LIMIT);
        self.log.drain(..excess);

        if done {
            self.job = None;
        }
    }

    /// Draws the end of the log, wrapped to the width of the panel, with a title that shows the
    /// state of the run.
    ///
    /// When the panel has the focus and a program is running, the line being typed appears after
    /// the log, followed by a cursor. Lines are wrapped by hand to know how many there are and show
    /// only the last ones that fit.
    pub fn render(&self, area: Rect, buf: &mut Buffer, border: Style, focused: bool) {
        let typing = focused && self.job.is_some();

        let state = if typing {
            "[type + Enter, Esc to cancel] "
        } else if self.job.is_some() {
            "[running, x to cancel] "
        } else if self.confirming.is_some() {
            "[confirm] "
        } else {
            ""
        };

        let title = if self.title.is_empty() {
            " OUTPUT ".to_owned()
        } else {
            format!(" OUTPUT - {} {state}", self.title)
        };

        let block = Block::bordered()
            .title(title)
            .border_style(border)
            .padding(Padding::horizontal(1));

        let inner = block.inner(area);
        let width = usize::from(inner.width.max(1));
        let mut log = strip(&String::from_utf8_lossy(&self.log));

        if typing {
            log.push_str(&self.typed);
            log.push('_');
        }

        let log = log.replace('\t', "    ");
        let mut lines: Vec<Line> = Vec::new();

        for line in log.lines() {
            let chars: Vec<char> = line.chars().collect();

            if chars.is_empty() {
                lines.push(Line::default());
            }

            for chunk in chars.chunks(width) {
                lines.push(Line::from(chunk.iter().collect::<String>()));
            }
        }

        let skip = lines.len().saturating_sub(usize::from(inner.height));

        Paragraph::new(lines.split_off(skip))
            .block(block)
            .render(area, buf);
    }
}

/// Removes terminal control codes from `text`, since they would corrupt the screen. Line breaks and
/// tabs are kept.
///
/// It recognises these sequences, all of which start with the escape character:
///
/// - `ESC [`, used for colours and cursor movement, which ends with a character from `@` to `~`.
/// - `ESC ]`, used for things like the window title, which ends with a bell or with another escape
///   followed by one more character.
/// - `ESC` followed by a character from space to `/`, which ends with one from `0` to `~`.
/// - Any other, which takes up a single character after the escape.
fn strip(text: &str) -> String {
    let mut chars = text.chars();
    let mut clean = String::with_capacity(text.len());

    while let Some(c) = chars.next() {
        match c {
            '\x1b' => match chars.next() {
                Some('[') => {
                    chars.find(|c| matches!(c, '@'..='~'));
                }
                Some(']') => {
                    if chars.find(|c| matches!(c, '\x07' | '\x1b')) == Some('\x1b') {
                        chars.next();
                    }
                }
                Some(' '..='/') => {
                    chars.find(|c| matches!(c, '0'..='~'));
                }
                _ => {}
            },
            '\n' | '\t' => clean.push(c),
            c if c.is_control() => {}
            c => clean.push(c),
        }
    }

    clean
}

/// Prevents a program from staying alive after Forge closes.
impl Drop for Output {
    /// Stops the running program, if there is one, and waits for it to end.
    fn drop(&mut self) {
        if let Some(job) = self.job.take() {
            job.stop();
        }
    }
}
