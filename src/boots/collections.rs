//! Lesson 7: vectors, iterators and hash maps.

use std::collections::HashMap;

/// Runs the vector, iterator and hash map examples in order.
pub fn run() {
    print_collection(&mut create_collection());
    manage_iterator();
    filter_iterator();
    update_shopping(shopping_list(&mut create_hashmap()));
}

/// Creates an empty vector of any type. `T` is inferred from how the caller uses the result.
fn create_collection<T>() -> Vec<T> {
    Vec::new()
}

/// Adds three items to the vector, prints it, removes the item at index 1 and prints it again.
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

/// Builds new vectors from an existing one with `filter` and `map`.
///
/// `iter` yields `&i32` and the closure of `filter` receives a reference to that, hence the `**x`.
/// The even numbers are collected as references into `numbers`, while the doubled ones are new
/// values.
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

/// Chains `filter` and `map` in a single pass: keeps the even numbers and doubles them. Nothing
/// runs until `collect` consumes the iterator.
fn filter_iterator() {
    let numbers: Vec<i32> = vec![2, 5, 8, 11, 14, 17, 20];
    print!("{:?} ", numbers);
    println!();

    let filtered: Vec<i32> = numbers
        .iter()
        .filter(|x: &&i32| **x % 2 == 0)
        .map(|x: &i32| x * 2)
        .collect();

    println!("Filtered even and doubled={:?}", filtered)
}

/// Creates an empty map from item name to amount.
fn create_hashmap() -> HashMap<String, u32> {
    HashMap::new()
}

/// Fills the map and practises reading, checking, updating and removing entries. Returns the same
/// mutable borrow so the caller can keep working with it.
///
/// A `HashMap` has no defined order, so the items may be printed differently on each run.
fn shopping_list(map: &mut HashMap<String, u32>) -> &mut HashMap<String, u32> {
    map.insert(String::from("Apple"), 3);
    map.insert(String::from("Orange"), 4);
    map.insert(String::from("Carrot"), 2);

    for (item, amount) in map.iter() {
        println!("{} of {}", amount, item);
    }

    let apple: &str = "Apple";
    let item: Option<&u32> = map.get(&String::from(apple));

    if map.contains_key(apple) {
        println!("There's {:?}(s)", &item);
    }

    let oranges: String= String::from("Orange");

    match map.get(&oranges) {
        Some(count) => { 
            map.insert(oranges, count + 2); 
        },
        None => { 
            map.insert(oranges, 1); 
        }
    }

    let carrot: String = String::from("Carrot");
    map.remove(&carrot);
    print_map(map);

    map
}

/// Updates the map with the `entry` API, which avoids a separate lookup before inserting.
///
/// - `or_insert` inserts a value only if the key is missing.
/// - `or_insert_with` does the same, but computes the value only when it is needed.
/// - `and_modify` changes the value only if the key already exists.
fn update_shopping(map: &mut HashMap<String, u32>) {
    let apple: String = String::from("Apple");
    map.entry(apple).or_insert(5);

    let banana: String = String::from("Banana");
    map.entry(banana).or_insert_with(|| 3);

    let orange: String = String::from("Orange");
    map.entry(orange).and_modify(|count: &mut u32| *count += 3);

    print_map(map);
}

/// Prints every entry of the map, amount first.
fn print_map(map: &mut HashMap<String, u32>) {
    for (i, j) in map.iter() {
        print!("Now={:?} of {:?}", j, i);
        println!()
    }
}