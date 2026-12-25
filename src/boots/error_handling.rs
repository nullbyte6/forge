use std::{
    error::Error,
    fmt,
    io::{Write, stdin, stdout},
    num::ParseIntError,
};

#[derive(Debug)]
enum AgeError {
    Empty,
    NotANumber(ParseIntError),
    OutOfRange(u32),
}

impl fmt::Display for AgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AgeError::Empty => write!(f, "nothing was typed"),
            AgeError::NotANumber(error) => write!(f, "not a number ({error})"),
            AgeError::OutOfRange(age) => write!(f, "{age} is out of range"),
        }
    }
}

impl Error for AgeError {}

impl From<ParseIntError> for AgeError {
    fn from(error: ParseIntError) -> Self {
        AgeError::NotANumber(error)
    }
}

pub fn run() {
    println!("\nForge - Error Handling");
    option_values();
    result_values();
    question_mark();
    boxed_errors();
    ask_age();
}

fn option_values() {
    let languages: [&str; 3] = ["Rust", "Python", "Java"];

    match languages.get(1) {
        Some(language) => println!("Found: {language}"),
        None => println!("Nothing there."),
    }

    let missing = languages.get(10).copied().unwrap_or("Unknown");
    println!("Index 10: {missing}");

    if let Some(length) = languages.first().map(|language| language.len()) {
        println!("First name has {length} letters");
    }
}

fn result_values() {
    for text in ["42", "forty two"] {
        match text.parse::<i32>() {
            Ok(value) => println!("Parsed: {value}"),
            Err(error) => println!("Could not parse '{text}': {error}"),
        }
    }
}

fn parse_age(text: &str) -> Result<u32, AgeError> {
    let text = text.trim();

    if text.is_empty() {
        return Err(AgeError::Empty);
    }

    let age: u32 = text.parse()?;

    if age > 130 {
        return Err(AgeError::OutOfRange(age));
    }

    Ok(age)
}

fn question_mark() {
    for text in ["30", "", "abc", "500"] {
        match parse_age(text) {
            Ok(age) => println!("'{text}' -> age {age}"),
            Err(error) => println!("'{text}' -> {error}"),
        }
    }
}

fn add_ages(first: &str, second: &str) -> Result<u32, Box<dyn Error>> {
    Ok(parse_age(first)? + parse_age(second)?)
}

fn boxed_errors() {
    match add_ages("20", "22") {
        Ok(total) => println!("Total: {total}"),
        Err(error) => println!("Error: {error}"),
    }

    match add_ages("20", "old") {
        Ok(total) => println!("Total: {total}"),
        Err(error) => println!("Error: {error}"),
    }
}

fn ask_age() {
    loop {
        print!("Type your age: ");
        let _ = stdout().flush();

        let mut input = String::new();

        match stdin().read_line(&mut input) {
            Ok(0) => break println!("\nNo input."),
            Ok(_) => {}
            Err(error) => break println!("Failed to read input: {error}"),
        }

        match parse_age(&input) {
            Ok(age) => break println!("Next year you will be {}", age + 1),
            Err(error) => println!("Try again: {error}"),
        }
    }
}
