pub fn run() {
    print_collection(&mut create_collection());
    manage_iterator();
}

fn create_collection<T>() -> Vec<T> {
    Vec::new()
}

fn print_collection(collection: &mut Vec<String>) {
    collection.push(String::from("Apple x2"));
    collection.push(String::from("Orange x5"));
    collection.push(String::from("Carrot x4"));

    for item in collection.iter() {
        println!("{item}")
    }

    collection.remove(1);
    
    for item in collection.iter() {
        println!("{item}")
    }
}

fn manage_iterator() {
    let numbers: Vec<i32> = vec![2, 5, 8, 11, 14, 17, 20];
    print!("{:?} ", numbers);
    println!();

    let even_numbers: Vec<&i32> = numbers
        .iter()
        .filter(|x: &&i32| **x % 2 == 0)
        .collect();

    println!("Even numbers: {:?}", even_numbers);

    let doubled: Vec<i32> = numbers
        .iter()
        .map(|x: &i32| x * 2)
        .collect();

    println!("Doubled: {:?}", doubled);
}