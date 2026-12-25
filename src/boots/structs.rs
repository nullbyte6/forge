//! Lesson 5: named, tuple and unit structs, and methods that take `self`, `&self` and `&mut self`.

/// Creates players and coordinates in different ways, then compares both styles of method: those
/// that modify a player in place and those that can be chained.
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

/// Builds a player called `name` with a score of 100, naming each field explicitly.
fn create_player(name: &str) -> Player {
    Player {
        name: String::from(name),
        score: 100,
    }
}

/// Overwrites the player's name and score through a mutable borrow and prints them.
fn print_player(p: &mut Player) {
    p.score = 250;
    p.name = String::from("Morgan");
    println!("Name={}", p.name);
    println!("Score={}", p.score);
}

/// Builds a `Coordinates` from two numbers, using an explicit `return`.
fn new_coords(a: i32, b: i32) -> Coordinates {
    return Coordinates(a, b);
}

/// Prints both values of a tuple struct, accessed by position with `.0` and `.1`.
fn show_coords() {
    let coords: Coordinates = new_coords(12, 25);
    println!("X: {}", coords.0);
    println!("Y: {}", coords.1);
}

/// Returns the only possible value of the unit struct `Marker`.
fn create_marker() -> Marker {
    Marker
}

/// Shows the struct update syntax: `..player1` fills in the fields that are not given.
///
/// Only `score` is taken from `player1`, and it is `Copy`, so nothing is moved out of `player1`.
/// Both lines are printed with the label `player1`, although the second one shows `player2`.
fn create_players(name: &String) {
    let player1: Player = create_player(&name);
    println!("player1={:?}", player1);

    let player2 = Player {
        name: String::from("Morgan"),
        ..player1
    };

    println!("player1={:?}", player2);
}

/// A player of the game. `Debug` allows printing it with `{:?}`.
#[derive(Debug)]
struct Player {
    /// Name of the player, owned by the struct.
    name: String,
    /// Points collected so far.
    score: u32,
}

/// Methods of `Player`. Those that take `self` by value and return `Self` can be chained; those
/// that take `&mut self` change the player in place.
impl Player {
    /// Creates a player with the given name and no points.
    fn new(name: String) -> Player {
        Player { 
            name, 
            score: 0
        }
    }

    /// Replaces the name and returns the player, so calls can be chained.
    fn set_name(mut self, name: String) -> Self {
        self.name = name;
        self
    }

    /// Adds `amount` to the score in place.
    fn increase_score(&mut self, amount: u32) {
        self.score += amount;
    }

    /// Replaces the score and returns the player, so calls can be chained.
    fn set_score(mut self, score: u32) -> Self {
        self.score = score;
        self
    }

    /// Adds `score` to the current one and returns the player, so calls can be chained.
    fn add_score(mut self, score: u32) -> Self {
        self.score += score;
        self
    }

    /// Returns whether the player has at least 1000 points.
    fn is_veteran(&self) -> bool {
        self.score >= 1000
    }

    /// Sets the score back to zero in place.
    fn reset_score(&mut self) {
        self.score = 0
    }

    /// Prints the player and returns it, which allows printing in the middle of a chain.
    fn show(self) -> Self {
        println!("Name={}", self.name);
        println!("Score={}", self.score);
        self
    }

    /// Prints the player and returns the same borrow. Unlike `show`, it never takes ownership.
    fn _show_borrowed(&self) -> &Self {
        println!("Name={}", self.name);
        println!("Score={}", self.score);
        self
    }

    /// Prints the player without returning anything.
    fn show_info(&self) {
        println!("Name={}", self.name);
        println!("Score={}", self.score);
    }

    /// Chainable version of `reset_score`.
    fn _reset(mut self) -> Self {
        self.score = 0;
        self
    }

    /// Consumes the player: it is dropped at the end of the method and cannot be used afterwards.
    fn delete(self) {
        println!("{} was removed from the game", self.name)
    }
}

/// A tuple struct holding the X and Y coordinates, in that order. Its fields have no names.
struct Coordinates(i32, i32);

/// A unit struct: it has no fields and stores no data.
struct Marker;