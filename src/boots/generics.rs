use std::fmt::Display;

trait Shape {
    fn name(&self) -> String;
    fn area(&self) -> f64;

    fn describe(&self) -> String {
        format!("{} with area {:.2}", self.name(), self.area())
    }
}

struct Circle {
    radius: f64,
}

struct Rectangle {
    width: f64,
    height: f64,
}

impl Shape for Circle {
    fn name(&self) -> String {
        "Circle".to_owned()
    }

    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}

impl Shape for Rectangle {
    fn name(&self) -> String {
        "Rectangle".to_owned()
    }

    fn area(&self) -> f64 {
        self.width * self.height
    }
}

struct Pair<T> {
    first: T,
    second: T,
}

impl<T> Pair<T> {
    fn new(first: T, second: T) -> Self {
        Self { first, second }
    }
}

impl<T: PartialOrd + Display> Pair<T> {
    fn show_largest(&self) {
        let largest = if self.first > self.second {
            &self.first
        } else {
            &self.second
        };

        println!("Largest of the pair: {largest}");
    }
}

pub fn run() {
    println!("\nForge - Generic Traits");
    generic_functions();
    generic_structs();
    static_dispatch();
    dynamic_dispatch();
}

fn largest<T: PartialOrd + Copy>(values: &[T]) -> Option<T> {
    let mut iter = values.iter().copied();
    let first = iter.next()?;

    Some(iter.fold(first, |best, value| if value > best { value } else { best }))
}

fn generic_functions() {
    println!("{:?}", largest(&[3, 9, 4]));
    println!("{:?}", largest(&[1.5, 0.5]));
    println!("{:?}", largest(&['a', 'z', 'm']));
    println!("{:?}", largest::<i32>(&[]));
}

fn generic_structs() {
    Pair::new(10, 20).show_largest();
    Pair::new("forge", "rust").show_largest();
}

fn print_shape(shape: &impl Shape) {
    println!("{}", shape.describe());
}

fn print_labeled<L, S>(label: L, shape: &S)
where
    L: Display,
    S: Shape,
{
    println!("{label}: {}", shape.describe());
}

fn static_dispatch() {
    let circle = Circle { radius: 2.0 };
    let rectangle = Rectangle {
        width: 3.0,
        height: 4.0,
    };

    print_shape(&circle);
    print_labeled("Second", &rectangle);
}

fn dynamic_dispatch() {
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle { radius: 1.0 }),
        Box::new(Rectangle {
            width: 2.0,
            height: 5.0,
        }),
    ];

    let total: f64 = shapes.iter().map(|shape| shape.area()).sum();

    for shape in &shapes {
        println!("{}", shape.describe());
    }

    println!("Total area: {total:.2}");
}
