pub fn run() {
    print_player();
}

fn print_player() {
    let player = Player {
        name: String::from("Diego"),
        score: 100,
    };

    println!("Name={}", player.name);
    println!("Score={}", player.score)
}

struct Player {
    name: String,
    score: u32,
}