//! Lesson 2: `loop` as an expression, nested loops, `break`, `continue` and loop labels.

use std::{io::{Write, stdin, stdout}};

/// Prints a title and runs the three loop examples in order.
pub fn run() {
    println!("\nForge - Control Flow");
    menu_loop();
    nested_loops();
    label_loops();
}

/// Asks for a menu option until a valid one is typed, then prints it.
///
/// Shows that `loop` is an expression: `break menu[value - 1]` ends the loop and hands the chosen
/// text to `result`.
///
/// If the input is closed, `read_line` returns 0 and the menu ends, since no more text can arrive.
///
/// # Panics
///
/// Panics if standard input cannot be read.
fn menu_loop() {
    let menu: [&str; 3] = ["Play", "Options", "Exit"];

    let result = loop {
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

                if value > 0 && value <= menu.len() {
                    break menu[value - 1];
                } else {
                    println!("Invalid option.");
                    continue;
                }
            }
            Err(_) => println!("Please enter a valid number."),
        }

    };
    
    println!("Selected: {result}");
}

/// Prints pairs of coordinates from a 5 by 5 grid, skipping some of them.
///
/// `continue` skips only the current pair when both numbers are equal. `break` leaves only the
/// inner loop when they add up to 6, so the outer loop moves on to the next `x`.
fn nested_loops() {
    for x in 0..5 {
        for y in 0..5 {
            if x == y {
                continue;
            }

            if x + y == 6 {
                break;
            }

            println!("({x}, {y}) ")
        }
    }
}

/// Shows how a label lets an inner loop end an outer one.
///
/// `break 'rows` stops both loops the first time `y` reaches 3, so only the first three columns of
/// row 0 are printed.
fn label_loops() {
    'rows: for x in 0..5 {
        for y in 0..5 {
            if y == 3 {
                break 'rows;
            }
            println!("Row {}, Column {}", x, y)
        }
    }
}