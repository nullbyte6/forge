fn main() {
    println!("Forge, Learning Rust from Scratch");
    let menu: [&str; 3] = ["Play", "Options", "Exit"];

    for (index, option) in menu.iter().enumerate() {
        println!("{}. {}", index + 1, option);
    }
}
