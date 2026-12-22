use std::{io::{Write, stdin, stdout}};

pub fn run() {
    println!("\nForge - Introduction");
    menu_loop();
    nested_loops();
    label_loops();
}

fn menu_loop() {
    let menu: [&str; 3] = ["Play", "Options", "Exit"];

    let result = loop {
        for (index, option) in menu.iter().enumerate() {
            println!("{}. {}", index + 1, option);
        }

        let mut input = String::new();

        print!("Select your option: ");
        let _ = stdout().flush();

        stdin().read_line(&mut input).expect("Failed to read input");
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