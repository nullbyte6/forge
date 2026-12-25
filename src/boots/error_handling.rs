//! Lesson 8: `Option`, `Result`, custom error types, the `?` operator and boxed errors.

use std::{
    error::Error,
    fmt,
    io::{Write, stdin, stdout},
    num::ParseIntError,
};

/// Everything that can go wrong when reading an age.
#[derive(Debug)]
enum AgeError {
    /// The text was empty or contained only whitespace.
    Empty,
    /// The text is not a valid `u32`. Keeps the original parsing error.
    NotANumber(ParseIntError),
    /// The number is valid but too large to be an age. Keeps the rejected number.
    OutOfRange(u32),
}

/// User-facing text of each error. `Display` is required by the `Error` trait.
impl fmt::Display for AgeError {
    /// Writes the message that describes the error.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AgeError::Empty => write!(f, "nothing was typed"),
            AgeError::NotANumber(error) => write!(f, "not a number ({error})"),
            AgeError::OutOfRange(age) => write!(f, "{age} is out of range"),
        }
    }
}

/// Marks `AgeError` as a standard error, which lets it be boxed as `Box<dyn Error>`. The default
/// methods are enough, so the body is empty.
impl Error for AgeError {}

/// Conversion that allows using `?` on a `parse` call inside a function that returns `AgeError`.
impl From<ParseIntError> for AgeError {
    /// Wraps the parsing error in `AgeError::NotANumber`.
    fn from(error: ParseIntError) -> Self {
        AgeError::NotANumber(error)
    }
}

/// Prints the lesson title and runs every example, ending with the interactive one.
pub fn run() {
    println!("\nForge - Error Handling");
    option_values();
    result_values();
    question_mark();
    boxed_errors();
    ask_age();
}

/// Handles values that may be missing with `match`, `unwrap_or`, `if let` and `map`. `get` returns
/// `None` for an index out of bounds instead of panicking.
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

/// Parses one valid and one invalid number, handling both outcomes with `match`.
fn result_values() {
    for text in ["42", "forty two"] {
        match text.parse::<i32>() {
            Ok(value) => println!("Parsed: {value}"),
            Err(error) => println!("Could not parse '{text}': {error}"),
        }
    }
}

/// Converts text into an age between 0 and 130, ignoring surrounding whitespace.
///
/// # Errors
///
/// Returns the `AgeError` that explains why the text was rejected. The `?` after `parse` converts
/// its error through `From`.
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

/// Tries `parse_age` with one valid text and one text for each kind of error.
fn question_mark() {
    for text in ["30", "", "abc", "500"] {
        match parse_age(text) {
            Ok(age) => println!("'{text}' -> age {age}"),
            Err(error) => println!("'{text}' -> {error}"),
        }
    }
}

/// Adds two ages written as text.
///
/// # Errors
///
/// Returns the first error found. `Box<dyn Error>` accepts any error type, and `?` boxes it
/// automatically.
fn add_ages(first: &str, second: &str) -> Result<u32, Box<dyn Error>> {
    Ok(parse_age(first)? + parse_age(second)?)
}

/// Calls `add_ages` with valid and invalid input. A boxed error can still be printed without
/// knowing its concrete type.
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

/// Asks for an age until a valid one is typed.
///
/// `read_line` returns `Ok(0)` when the input is closed; the loop ends there, since no more text
/// can arrive. It also ends if reading fails.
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
