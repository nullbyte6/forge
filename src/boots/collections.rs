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

    print!("[");
    for (index, n) in 
    numbers.iter().enumerate() {
        if index + 1 < numbers.len() {
            print!("{n}, ")
        } else {
            print!("{n}")
        }
    }
    print!("]");

    for n in numbers.iter().filter(|x|x.is_positive()) {
        for (index, _) in 
        numbers.iter().enumerate() {
            if index + 1 < numbers.len() {
                print!("{n}, ")
            } else {
                print!("{n}")
            }
        }
    }
}