pub fn run() {
    print_collection(&mut create_collection());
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

fn manage_iterator<T>(collection: &mut Vec<T>) {
    
}