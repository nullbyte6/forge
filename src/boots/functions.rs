pub fn run() {
    calculate1();
    let number = sum_param(15, 25);
    println!("Result is {number}");

    let (a,b) = tuple_return();
    println!("{a}, {b}");

    let (name,score,status) = get_player_data();
    println!("{name}, {score}, {status}")
}

fn calculate1() -> i32 {
    10 + 20
}

fn sum_param(a: i32, b: i32) -> i32 {
    a + b
}

fn tuple_return() -> (i32, i32) {
    (10, 20)
}

fn get_player_data() -> (String, u32, bool) {
    let name = String::from("Diego");
    (name, 150, true)
}