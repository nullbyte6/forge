//! Lesson 6: enums whose variants carry data, and `match` to take that data out.

use crate::boots::enums::{Direction::{*}};

/// Moves the player once in every direction and sends one message of each kind.
pub fn run() {
    for dir in Direction::values() {
        println!("{}", move_player(dir));
    }

    send(Message::Quit);
    send(Message::Move { x: 10, y: 20 });
    send(Message::Write(String::from("Hello World")));
    send(Message::ChangeColor(255, 128, 0));
}

/// Describes a movement. Each arm binds the distance stored in the variant, and the compiler checks
/// that no direction is missing.
fn move_player(dir: Direction) -> String {
    match dir {
        Direction::North(distance) => {
            format!("Moving north: {distance}m")
        }
        Direction::East(distance) => {
            format!("Moving east: {distance}m")
        }
        Direction::South(distance) => {
            format!("Moving south: {distance}m")
        }
        Direction::West(distance) => {
            format!("Moving west: {distance}m")
        }
    }
}

/// Prints the action that matches the message, destructuring each kind of variant: unit,
/// struct-like and tuple-like.
fn send(message: Message) {
    match message {
        Message::Quit => {
            println!("Quitting, message received");
        }

        Message::Move { x, y } => {
            println!("Moving to coordinates: ({x}, {y})");
        }

        Message::Write(text) => {
            println!("{text}");
        }

        Message::ChangeColor(r, g, b) => {
            println!("Changing color to RGB({r}, {g}, {b})");
        }
    }
}

/// A cardinal direction together with the distance to travel, in metres.
#[derive(Debug)]
enum Direction {
    /// Distance to the north.
    North(u32),
    /// Distance to the east.
    East(u32),
    /// Distance to the south.
    South(u32),
    /// Distance to the west.
    West(u32)
}

/// Helpers of `Direction`.
impl Direction {
    /// Returns the four directions, each with a distance of 15. Rust has no built-in way to list
    /// the variants of an enum, so they are written by hand. The glob import at the top of the file
    /// allows naming them without the `Direction::` prefix.
    fn values() -> [Direction; 4] {
        [North(15), East(15), South(15), West(15)]
    }
}

/// A message for the game. Each variant can hold different data.
#[derive(Debug)]
enum Message {
    /// Ends the game. Carries no data.
    Quit,
    /// Moves to a position, with named fields.
    Move { x: i32, y: i32 },
    /// Prints the given text.
    Write(String),
    /// Changes the colour to the given red, green and blue values.
    ChangeColor(u8, u8, u8),
}