//! Lesson 3: parameters, return values, tuples, `match` and a first look at `Result` with `?`.

/// Calls every example function and prints what it returns.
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

/// Returns 30. The last expression of a function, written without a semicolon, is its return value.
fn calculate1() -> i32 {
    10 + 20
}

/// Returns the sum of `a` and `b`.
fn sum_param(a: i32, b: i32) -> i32 {
    a + b
}

/// Returns two numbers at once in a tuple, which the caller destructures.
fn tuple_return() -> (i32, i32) {
    (10, 20)
}

/// Returns a tuple that mixes types: the player's name, score and status.
fn get_player_data() -> (String, u32, bool) {
    let name = String::from("Diego");
    (name, 150, true)
}

/// Applies `operator` to `a` and `b`. Any unknown operator is treated as an addition.
///
/// # Panics
///
/// Panics when dividing by zero; `calculate_adv` is the version that reports it as an error.
fn calculate(a: i32, b: i32, operator: char) -> i32 {
    match operator {
        '+' => a + b,
        '-' => a - b,
        '*' => a * b,
        '/' => a / b,
        _ => a + b,
    }
}

/// Applies `operator` to `a` and `b`, reporting failures instead of panicking.
///
/// The guard `'/' if b != 0` handles valid divisions, so the next `'/'` arm is only reached when
/// `b` is zero.
///
/// # Errors
///
/// Returns a message if the division is by zero or the operator is unknown.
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

/// Divides by zero on purpose to show an error travelling to the caller: `?` returns early with the
/// `Err` from `calculate_adv`.
fn perform_calculation() -> Result<i32, String> {
    let result = calculate_adv(10, 0, '/');
    Ok(result?)
}

/// Chains two calculations, `(10 + 5) * 2`. The first `?` unwraps the partial result so it can be
/// used in the second call.
fn do_calculation() -> Result<i32, String> {
    let result = calculate_adv(10, 5, '+')?;
    let actual_result: Result<i32, String> = calculate_adv(result, 2, '*');
    Ok(actual_result?)
}