use std::path::Path;

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    text::Line,
    widgets::{Block, Padding, Paragraph, Widget},
};

use crate::tui::runner::{self, Event, Job, Plan};

const LIMIT: usize = 64 * 1024;
const EVENTS_PER_POLL: usize = 256;

#[derive(Default)]
pub struct Output {
    title: String,
    log: Vec<u8>,
    confirming: Option<Plan>,
    job: Option<Job>,
    typed: String,
}

impl Output {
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

    pub fn message(&mut self, title: &str, text: String) {
        if self.job.is_none() {
            self.title = title.to_owned();
            self.log = text.into_bytes();
        }
    }

    pub fn is_confirming(&self) -> bool {
        self.confirming.is_some()
    }

    pub fn confirm(&mut self) {
        if let Some(plan) = self.confirming.take() {
            self.log.clear();
            self.typed.clear();
            self.job = Some(runner::start(plan));
        }
    }

    pub fn discard(&mut self) {
        if self.confirming.take().is_some() {
            self.log = b"Not run.".to_vec();
        }
    }

    pub fn is_running(&self) -> bool {
        self.job.is_some()
    }

    pub fn push(&mut self, c: char) {
        self.typed.push(c);
    }

    pub fn pop(&mut self) {
        self.typed.pop();
    }

    pub fn submit(&mut self) {
        if let Some(job) = &self.job {
            let line = std::mem::take(&mut self.typed) + "\n";

            self.log.extend_from_slice(line.as_bytes());
            job.send(line.into_bytes());
        }
    }

    pub fn close_input(&self) {
        if let Some(job) = &self.job {
            job.close_input();
        }
    }

    pub fn cancel(&mut self) {
        if let Some(job) = &self.job {
            job.cancel();
        }
    }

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

impl Drop for Output {
    fn drop(&mut self) {
        if let Some(job) = self.job.take() {
            job.stop();
        }
    }
}
