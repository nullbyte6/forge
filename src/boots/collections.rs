pub fn run() {
    print_inventory(&mut create_inv());
}

fn create_inv() -> Vec<String> {
    Vec::new()
}

fn print_inventory(inventory: &mut Vec<String>) {
    inventory.push(String::from("Apple x2"));
    inventory.push(String::from("Orange x5"));
    inventory.push(String::from("Carrot x4"));

    for item in inventory {
        println!("{item}")
    }
}