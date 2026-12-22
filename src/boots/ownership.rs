pub fn run() {
    let name = String::from("Diego");
    println!("Hello, {name}");

    let second_name = &name;
    println!("name={name}");
    println!("second_name={second_name}");
}