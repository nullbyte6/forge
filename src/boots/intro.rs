
use std::io::{stdin, stdout, Write};

pub fn run() {
    println!("\nForge - Introduction");
    menu_loop();
}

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

        stdin().read_line(&mut input).expect("Failed to read input");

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
