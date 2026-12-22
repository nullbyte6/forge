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
    
    let result = append_suffix(&mut name);
    println!("Modified: {result}");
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