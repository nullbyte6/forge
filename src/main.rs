fn main() {
    println!("<-- FORGE -->");
    let menu: [&str; 3] = [
        "Play",
        "Options",
        "Exit"
    ];
    
    for menu_option in menu {
        println!("{menu_option}")
    }
}
