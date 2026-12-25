//! Terminal application of Forge.
//!
//! - `app` owns every panel, runs the main loop and routes the keys.
//! - `terminal` sets up and restores the real terminal.
//! - `explorer`, `source` and `output` are the three panels, from left to right.
//! - `search` temporarily replaces the explorer; `prompt` and `help` are popups drawn on top.
//! - `runner` decides how to run a file and does it in the background.
//! - `editor` opens files in an external editor.

pub mod app;
pub mod terminal;
pub mod source;
pub mod output;
pub mod explorer;
pub mod runner;
pub mod editor;
pub mod search;
pub mod prompt;
pub mod help;