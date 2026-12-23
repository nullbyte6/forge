pub fn run() {
    calculate1();
    let number: i32 = sum_param(15, 25);
    println!("Result is {number}");

    let (a,b) = tuple_return();
    println!("{a}, {b}");

    let (name,score,status) = get_player_data();
    println!("{name}, {score}, {status}");

    let r1: i32 = calculate(20, 4, '/');
    let r2: i32 = calculate(8, 3, '*');
    let r3: i32 = calculate(15, 7, '-');
    println!("r1={r1}, r2={r2}, r3={r3}");

    let result : Result<i32, String> = perform_calculation();
    println!("result={result:?}");

    let result : Result<i32, String> = do_calculation();
    println!("actual_result={result:?}")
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

fn calculate(a: i32, b: i32, operator: char) -> i32 {
    match operator {
        '+' => a + b,
        '-' => a - b,
        '*' => a * b,
        '/' => a / b,
        _ => a + b,
    }
}

fn calculate_adv(a: i32, b: i32, operator: char) -> Result<i32, String> {
    match operator {
        '+' => Ok(a+b),
        '-' => Ok(a-b),
        '*' => Ok(a*b),
        '/' if b != 0 => Ok(a / b),
        '/' => Err(String::from("Division by zero")),
        _ => Err(String::from("Unknown operator")),
    }
}

fn perform_calculation() -> Result<i32, String> {
    let result = calculate_adv(10, 0, '/');
    Ok(result?)
}

fn do_calculation() -> Result<i32, String> {
    let result = calculate_adv(10, 5, '+')?;
    let actual_result: Result<i32, String> = calculate_adv(result, 2, '*');
    Ok(actual_result?)
}