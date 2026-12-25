//! Lesson 9: traits, generic types and functions, and static versus dynamic dispatch.

use std::fmt::Display;

/// Behaviour shared by every shape. Implementors provide `name` and `area`, and get `describe` for
/// free.
trait Shape {
    /// Returns the name of the shape.
    fn name(&self) -> String;
    /// Returns the area of the shape.
    fn area(&self) -> f64;

    /// Describes the shape by its name and its area with two decimals. This is a default method,
    /// which implementors may override.
    fn describe(&self) -> String {
        format!("{} with area {:.2}", self.name(), self.area())
    }
}

/// A circle defined by its radius.
struct Circle {
    /// Distance from the centre to the edge.
    radius: f64,
}

/// A rectangle defined by its sides.
struct Rectangle {
    /// Horizontal side.
    width: f64,
    /// Vertical side.
    height: f64,
}

/// `Shape` for circles.
impl Shape for Circle {
    /// Returns `"Circle"`.
    fn name(&self) -> String {
        "Circle".to_owned()
    }

    /// Returns pi times the radius squared.
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}

/// `Shape` for rectangles.
impl Shape for Rectangle {
    /// Returns `"Rectangle"`.
    fn name(&self) -> String {
        "Rectangle".to_owned()
    }

    /// Returns the width times the height.
    fn area(&self) -> f64 {
        self.width * self.height
    }
}

/// Two values of the same type, whatever that type is.
struct Pair<T> {
    /// First value.
    first: T,
    /// Second value.
    second: T,
}

/// Methods available for a pair of any type.
impl<T> Pair<T> {
    /// Creates a pair from its two values.
    fn new(first: T, second: T) -> Self {
        Self { first, second }
    }
}

/// Methods available only when the values can be compared and printed.
impl<T: PartialOrd + Display> Pair<T> {
    /// Prints the larger value, or the second one when neither is greater. It works with
    /// references, so `T` does not need to be `Copy`.
    fn show_largest(&self) {
        let largest = if self.first > self.second {
            &self.first
        } else {
            &self.second
        };

        println!("Largest of the pair: {largest}");
    }
}

/// Prints the lesson title and runs every example.
pub fn run() {
    println!("\nForge - Generic Traits");
    generic_functions();
    generic_structs();
    static_dispatch();
    dynamic_dispatch();
}

/// Returns the largest value of the slice, or `None` if it is empty.
///
/// `PartialOrd` allows the comparison and `Copy` allows taking values out of the slice without
/// borrowing it. The `?` returns `None` early when there is no first element.
fn largest<T: PartialOrd + Copy>(values: &[T]) -> Option<T> {
    let mut iter = values.iter().copied();
    let first = iter.next()?;

    Some(iter.fold(first, |best, value| if value > best { value } else { best }))
}

/// Calls `largest` with integers, floats and characters. The empty slice gives no hint about its
/// type, so it is specified with `largest::<i32>`.
fn generic_functions() {
    println!("{:?}", largest(&[3, 9, 4]));
    println!("{:?}", largest(&[1.5, 0.5]));
    println!("{:?}", largest(&['a', 'z', 'm']));
    println!("{:?}", largest::<i32>(&[]));
}

/// Creates pairs of two different types and prints the larger value of each.
fn generic_structs() {
    Pair::new(10, 20).show_largest();
    Pair::new("forge", "rust").show_largest();
}

/// Prints the description of any shape. `&impl Shape` is short for a generic parameter bound by
/// `Shape`.
fn print_shape(shape: &impl Shape) {
    println!("{}", shape.describe());
}

/// Prints the description of a shape after a label. Uses a `where` clause to keep the signature
/// readable with several bounds.
fn print_labeled<L, S>(label: L, shape: &S)
where
    L: Display,
    S: Shape,
{
    println!("{label}: {}", shape.describe());
}

/// Calls generic functions with concrete types. The compiler generates one version per type, so
/// which method to call is decided at compile time.
fn static_dispatch() {
    let circle = Circle { radius: 2.0 };
    let rectangle = Rectangle {
        width: 3.0,
        height: 4.0,
    };

    print_shape(&circle);
    print_labeled("Second", &rectangle);
}

/// Stores different shapes in one vector as `Box<dyn Shape>`. Their concrete types are unknown at
/// compile time, so each method is looked up at run time.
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
