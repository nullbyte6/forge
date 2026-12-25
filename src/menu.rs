//! Original text menu of Forge, kept for reference. The TUI replaced it, so nothing calls it
//! anymore.

use std::io::{stdin, stdout, Write};

/// Prints the list of lessons, reads a number from standard input and runs the matching lesson.
///
/// The menu is shown again after each lesson and after any invalid input. The loop ends when
/// `choice` equals the number of entries, so the last lesson, Generic Traits, also closes the menu
/// once it finishes.
///
/// If the input is closed, `read_line` returns 0 and the menu ends, since no more text can arrive.
///
/// # Panics
///
/// Panics if standard input cannot be read.
pub fn _run() {
    println!("Forge, Learning Rust from Scratch");

    let menu: [&str; _] = [
        "Introduction", 
        "Control Flow", 
        "Functions",
        "Ownership and Borrowing",
        "Structs and Impl Methods",
        "Enums",
        "Collections and Iterators",
        "Error Handling",
        "Generic Traits"
    ];

    let mut choice: usize = 0;
    while choice != menu.len() {
        for (index, option) in menu.iter().enumerate() {
            println!("{}. {}", index + 1, option);
        }

        let mut input: String = String::new();

        print!("Select your option: ");
        let _ = stdout().flush();

        let read = stdin().read_line(&mut input).expect("Failed to read input");

        if read == 0 {
            println!("\nNo input.");
            return;
        }

        match input.trim().parse::<usize>() {
            Ok(value) => {
                choice = value;

                match choice {
                    1 => crate::boots::intro::run(),
                    2 => crate::boots::control_flow::run(),
                    3 => crate::boots::functions::run(),
                    4 => crate::boots::ownership::run(),
                    5 => crate::boots::structs::run(),
                    6 => crate::boots::enums::run(),
                    7 => crate::boots::collections::run(),
                    8 => crate::boots::error_handling::run(),
                    9 => crate::boots::generics::run(),
                    _ => {
                        println!("Invalid option.");
                        choice = 0;
                    }
                }
            }
            Err(_) => println!("Please enter a valid number."),
        }
        println!()
    }
}