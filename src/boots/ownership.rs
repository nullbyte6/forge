pub fn run() {
    let name = String::from("Diego");
    println!("Hello, {name}");

    let second_name = &name;
    println!("name={name}");
    println!("second_name={second_name}");

    print_name(&name);
    println!("Still available: {name}");
}

fn print_name(name: &str) {
    println!("{name}")
}