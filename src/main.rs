use std::io::{Write, stdin, stdout};

fn main() {
    println!("Forge, Learning Rust from Scratch");

    let menu: [&str; 3] = ["Play", "Options", "Exit"];
    let mut choice: usize = 0;

    while choice != menu.len() {
        for (index, option) in menu.iter().enumerate() {
            println!("{}. {}", index + 1, option);
        }

        let mut s = String::new();

        print!("Select your option: ");
        let _ = stdout().flush();

        stdin()
            .read_line(&mut s)
            .expect("Failed to read input");

        match s.trim().parse::<usize>() {
            Ok(value) => {
                choice = value;

                if choice > 0 && choice <= menu.len() {
                    
                } else {
                    println!("Invalid option.");
                }
            }
            Err(_) => println!("Please enter a valid number."),
        }
    }

    println!("Goodbye!");
}