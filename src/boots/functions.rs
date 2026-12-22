pub fn run() {
    calculate1();
    let number = sum_param(15, 25);
    println!("Result is {number}")
}

fn calculate1() -> i32 {
    10 + 20
}

fn sum_param(a: i32, b: i32) -> i32 {
    a + b
}