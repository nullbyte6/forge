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

fn print_name(name: &str) {
    println!("{name}")
}

fn change_name(name: &mut String) {
    *name = String::from("Morgan");
    println!("{name}")
}

fn append_suffix(word: &mut String) -> String {
    word.push_str(" by NB6");
    word.clone()
}

fn get_reference<'a>(value: &'a String) -> &'a String {
    value
}

fn _get_reference2<'a>(first: &'a String, _second: &'a String) -> &'a String {
    first
}

fn longest<'a>(first: &'a String, _second: &String) -> &'a String {
    first
}

fn _longest<'a>(first: &'a String, second: &'a String) -> &'a String {
    if first.len() > second.len() {
        first
    } else {
        second
    }
}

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

struct Excerpt<'a> {
    text: &'a str,
}

struct ExcerptAdv<'a> {
    first: &'a str,
    second: &'a str,
}

struct BookExcerpt<'a> {
    title: &'a str,
    author: &'a str
}

impl<'a> BookExcerpt<'a> {
    fn new(title: &'a str) -> Self {
        BookExcerpt { 
            title, 
            author: "value"
        }
    }

    fn show(&self) {
        println!("title={}", self.title);
        println!("author={}", self.author)
    }

    fn get_title(&self) -> &'a str {
        self.title
    }
}

struct Comparison<'a> {
    first: &'a str,
    second: &'a str,
}

impl<'a> Comparison<'a> {
    fn longest(&self) -> &'a str {
        if self.first.len() > self.second.len() {
            self.first
        } else {
            self.second
        }
    }
}