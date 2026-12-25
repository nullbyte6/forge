//! Lesson 4: ownership, shared and mutable borrowing, and lifetimes.

/// Walks through the examples: borrowing a `String`, changing it through a mutable reference,
/// returning references, and storing references inside structs.
///
/// The inner block shows what the signature of `longest` allows: `result` is still valid after
/// `second` is dropped, because its lifetime is tied only to `first`.
pub fn run() {
    let mut name = String::from("Diego");
    println!("Hello, {name}");

    let second_name = &name;
    println!("name={name}");
    println!("second_name={second_name}");

    print_name(&name);
    println!("Still available: {name}");

    change_name(&mut name);
    println!("New name: {name}");

    println!("Original: {name}");
    
    let result: String = append_suffix(&mut name);
    println!("Modified: {result}");

    let reference: &String = get_reference(&name);
    println!("{reference}");

    let first: String = String::from("Hello");
    let result: &String;

    {
        let second: String = String::from(" World!");
        result = longest(&first, &second);
    }

    println!("{result}");

    let text: String = String::from("Learning Rust");
    let excerpt: Excerpt<'_> = Excerpt { text: &text };

    println!("{}", excerpt.text);

    let first: String = String::from("Ownership");
    let second: String = String::from("Borrowing");

    let excerpt: ExcerptAdv<'_> = ExcerptAdv {
        first: &first,
        second: &second,
    };

    println!("{} and {}", excerpt.first, excerpt.second);
    books_and_more_books();
}

/// Prints a name through a shared borrow, so the caller keeps ownership of it.
fn print_name(name: &str) {
    println!("{name}")
}

/// Replaces the caller's `String` through a mutable borrow. The `*` dereferences the borrow to
/// assign to the original value.
fn change_name(name: &mut String) {
    *name = String::from("Morgan");
    println!("{name}")
}

/// Appends a suffix to the caller's `String` in place and returns an independent copy of the
/// result.
fn append_suffix(word: &mut String) -> String {
    word.push_str(" by NB6");
    word.clone()
}

/// Returns the same reference it receives. The lifetime `'a` states that the output lives as long
/// as the input; the compiler could infer it here, it is written out for practice.
fn get_reference<'a>(value: &'a String) -> &'a String {
    value
}

/// Always returns `first`. Both parameters share the lifetime `'a`, so the result is limited by the
/// shorter of the two borrows even though `_second` is never returned.
fn _get_reference2<'a>(first: &'a String, _second: &'a String) -> &'a String {
    first
}

/// Returns `first` without comparing anything, despite its name.
///
/// Only `first` carries the lifetime `'a`, so the result does not depend on how long `_second`
/// lives. `_longest` does the real comparison.
fn longest<'a>(first: &'a String, _second: &String) -> &'a String {
    first
}

/// Returns the longer of the two strings, or `second` when they are equally long.
///
/// Either one can be returned, so both need the lifetime `'a` and must outlive the result.
fn _longest<'a>(first: &'a String, second: &'a String) -> &'a String {
    if first.len() > second.len() {
        first
    } else {
        second
    }
}

/// Practises structs that hold references: creates two books, prints them and compares their
/// titles.
fn books_and_more_books() {
    println!("\n--- Books and More Books ---");
    let title: String = String::from("The Rust Programming Language");
    let book: BookExcerpt<'_> = BookExcerpt::new(&title);
    book.show();

    let book_title: &str = book.get_title();
    println!("Book title: {book_title}");

    println!("Title length: {}", book.get_title().len());
    let second_title: String = String::from("Programming Rust");
    let second_book: BookExcerpt<'_> = BookExcerpt::new(&second_title);

    second_book.show();

    let comparison: Comparison<'_> = Comparison {
        first: book.get_title(),
        second: second_book.get_title(),
    };

    println!(
        "Longest title: {}",
        comparison.longest()
    );

    println!(
        "Longest title length: {}",
        comparison.longest().len()
    );

    let excerpt: ExcerptAdv<'_> = ExcerptAdv {
        first: book.get_title(),
        second: second_book.get_title(),
    };

    println!(
        "Books: {} and {}",
        excerpt.first,
        excerpt.second
    );
}

/// A struct that borrows its text. The lifetime `'a` prevents an `Excerpt` from outliving the
/// string it points to.
struct Excerpt<'a> {
    /// Borrowed text.
    text: &'a str,
}

/// Two borrowed texts that share a single lifetime, so the struct is valid only while both are.
struct ExcerptAdv<'a> {
    /// First borrowed text.
    first: &'a str,
    /// Second borrowed text.
    second: &'a str,
}

/// A book described by borrowed text.
struct BookExcerpt<'a> {
    /// Title of the book.
    title: &'a str,
    /// Author of the book.
    author: &'a str
}

/// Constructor and accessors of `BookExcerpt`.
impl<'a> BookExcerpt<'a> {
    /// Creates a book with the given title. The author is always the placeholder `"value"`, a
    /// string literal and therefore valid for any lifetime.
    fn new(title: &'a str) -> Self {
        BookExcerpt { 
            title, 
            author: "value"
        }
    }

    /// Prints the title and the author.
    fn show(&self) {
        println!("title={}", self.title);
        println!("author={}", self.author)
    }

    /// Returns the title with the lifetime `'a` of the original text rather than that of `&self`,
    /// so it can outlive the `BookExcerpt` itself.
    fn get_title(&self) -> &'a str {
        self.title
    }
}

/// A pair of borrowed texts to compare.
struct Comparison<'a> {
    /// First text to compare.
    first: &'a str,
    /// Second text to compare.
    second: &'a str,
}

/// Comparison logic of the pair.
impl<'a> Comparison<'a> {
    /// Returns the longer text measured in bytes, or `second` when they are equally long.
    fn longest(&self) -> &'a str {
        if self.first.len() > self.second.len() {
            self.first
        } else {
            self.second
        }
    }
}