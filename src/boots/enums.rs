use crate::boots::enums::{Direction::{*}};

pub fn run() {
    for dir in Direction::values() {
        println!("{}", move_player(dir));
    }

    send(Message::Quit);
    send(Message::Move { x: 10, y: 20 });
    send(Message::Write(String::from("Hello World")));
    send(Message::ChangeColor(255, 128, 0));
}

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

#[derive(Debug)]
enum Direction {
    North(u32),
    East(u32),
    South(u32),
    West(u32)
}

impl Direction {
    fn values() -> [Direction; 4] {
        [North(15), East(15), South(15), West(15)]
    }
}

#[derive(Debug)]
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(u8, u8, u8),
}