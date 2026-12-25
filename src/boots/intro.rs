//! Lesson 1: variables, arrays, `while` loops and reading input from the keyboard.

use std::io::{stdin, stdout, Write};

/// Prints the lesson title and starts the example menu.
pub fn run() {
    println!("\nForge - Introduction");
    menu_loop();
}

/// Shows a three option menu until the user picks the last one, "Exit".
///
/// The input is parsed as a `usize`, so letters and negative numbers are rejected by `parse`, while
/// numbers outside the menu are rejected by the range check. Options are shown from 1 but the array
/// is indexed from 0, hence `choice - 1`.
///
/// If the input is closed, `read_line` returns 0 and the menu ends, since no more text can arrive.
///
/// # Panics
///
/// Panics if standard input cannot be read.
fn menu_loop() {
    let menu: [&str; 3] = ["Play", "Options", "Exit"];
    let mut choice: usize = 0;

    while choice != menu.len() {
        for (index, option) in menu.iter().enumerate() {
            println!("{}. {}", index + 1, option);
        }

        let mut input = String::new();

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

                if choice > 0 && choice <= menu.len() {
                    println!("Selected: {}", menu[choice - 1]);
                } else {
                    println!("Invalid option.");
                }
            }
            Err(_) => println!("Please enter a valid number."),
        }
    }
}
