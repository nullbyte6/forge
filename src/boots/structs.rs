pub fn run() {
    let name: String = String::from("Diego");
    let _marker: Marker = create_marker();
    print_player(&mut create_player(&name));
    show_coords();
    create_players(&name);
    
    let mut player: Player = create_player(&name);
    player.increase_score(50);
    player.show_info();
    player.reset_score();
    player.show_info();

    let mut player: Player = Player::new(String::from("John"));
    player.score = 1001;

    if player.is_veteran() {
        println!("{}'s score is a veteran!", player.name)
    } else {
        println!("{}'s score is not a veteran!", player.name)
    }

    let player: Player = Player::new(String::from("Diego"))
        .set_score(100)
        .add_score(250)
        .show()
        .set_name(String::from("Morgan"))
        .show();

    player.delete();

}

fn create_player(name: &str) -> Player {
    Player {
        name: String::from(name),
        score: 100,
    }
}

fn print_player(p: &mut Player) {
    p.score = 250;
    p.name = String::from("Morgan");
    println!("Name={}", p.name);
    println!("Score={}", p.score);
}

fn new_coords(a: i32, b: i32) -> Coordinates {
    return Coordinates(a, b);
}

fn show_coords() {
    let coords: Coordinates = new_coords(12, 25);
    println!("X: {}", coords.0);
    println!("Y: {}", coords.1);
}

fn create_marker() -> Marker {
    Marker
}

fn create_players(name: &String) {
    let player1: Player = create_player(&name);
    println!("player1={:?}", player1);

    let player2 = Player {
        name: String::from("Morgan"),
        ..player1
    };

    println!("player1={:?}", player2);
}

#[derive(Debug)]
struct Player {
    name: String,
    score: u32,
}

impl Player {
    fn new(name: String) -> Player {
        Player { 
            name, 
            score: 0
        }
    }

    fn set_name(mut self, name: String) -> Self {
        self.name = name;
        self
    }

    fn increase_score(&mut self, amount: u32) {
        self.score += amount;
    }

    fn set_score(mut self, score: u32) -> Self {
        self.score = score;
        self
    }

    fn add_score(mut self, score: u32) -> Self {
        self.score += score;
        self
    }

    fn is_veteran(&self) -> bool {
        self.score >= 1000
    }

    fn reset_score(&mut self) {
        self.score = 0
    }

    fn show(self) -> Self {
        println!("Name={}", self.name);
        println!("Score={}", self.score);
        self
    }

    fn _show_borrowed(&self) -> &Self {
        println!("Name={}", self.name);
        println!("Score={}", self.score);
        self
    }

    fn show_info(&self) {
        println!("Name={}", self.name);
        println!("Score={}", self.score);
    }

    fn _reset(mut self) -> Self {
        self.score = 0;
        self
    }

    fn delete(self) {
        println!("{} was removed from the game", self.name)
    }
}

struct Coordinates(i32, i32);

struct Marker;