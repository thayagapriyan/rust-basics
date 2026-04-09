// ============================================
// Rust Basics - Sample Programs
// ============================================

fn main() {
    println!("=== Rust Basics ===\n");

    variables_and_types();
    ownership_and_borrowing();
    structs_and_enums();
    control_flow();
    collections();
    error_handling();
    closures_and_iterators();
}

// --- 1. Variables and Types ---
fn variables_and_types() {
    println!("--- Variables and Types ---");

    // Immutable by default
    let x = 5;
    println!("x = {x}");

    // Mutable variable
    let mut y = 10;
    y += 5;
    println!("y = {y}");

    // Type annotations
    let float: f64 = 3.14;
    let is_active: bool = true;
    let letter: char = 'R';
    println!("float={float}, active={is_active}, letter={letter}");

    // Shadowing
    let x = x + 1;
    let x = x * 2;
    println!("shadowed x = {x}");

    // Tuples and destructuring
    let point = (3, 4);
    let (px, py) = point;
    println!("point = ({px}, {py})");

    // Arrays
    let arr = [1, 2, 3, 4, 5];
    println!("third element = {}", arr[2]);

    println!();
}

// --- 2. Ownership and Borrowing ---
fn ownership_and_borrowing() {
    println!("--- Ownership and Borrowing ---");

    // Ownership transfer (move)
    let s1 = String::from("hello");
    let s2 = s1; // s1 is moved to s2
    println!("s2 = {s2}");

    // Clone for deep copy
    let s3 = s2.clone();
    println!("s2 = {s2}, s3 = {s3}");

    // Borrowing (immutable reference)
    let len = calculate_length(&s3);
    println!("length of '{s3}' = {len}");

    // Mutable borrowing
    let mut s = String::from("hello");
    append_world(&mut s);
    println!("after mutation: {s}");

    println!();
}

fn calculate_length(s: &String) -> usize {
    s.len()
}

fn append_world(s: &mut String) {
    s.push_str(", world!");
}

// --- 3. Structs and Enums ---
#[derive(Debug)]
struct Rectangle {
    width: f64,
    height: f64,
}

impl Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }

    fn is_square(&self) -> bool {
        (self.width - self.height).abs() < f64::EPSILON
    }
}

#[derive(Debug)]
enum Shape {
    Circle(f64),
    Rect(Rectangle),
    Triangle { base: f64, height: f64 },
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(r) => std::f64::consts::PI * r * r,
            Shape::Rect(rect) => rect.area(),
            Shape::Triangle { base, height } => 0.5 * base * height,
        }
    }
}

fn structs_and_enums() {
    println!("--- Structs and Enums ---");

    let rect = Rectangle { width: 10.0, height: 5.0 };
    println!("rect = {rect:?}, area = {}", rect.area());
    println!("is square? {}", rect.is_square());

    let shapes: Vec<Shape> = vec![
        Shape::Circle(3.0),
        Shape::Rect(Rectangle { width: 4.0, height: 6.0 }),
        Shape::Triangle { base: 5.0, height: 8.0 },
    ];
    for shape in &shapes {
        println!("{shape:?} -> area = {:.2}", shape.area());
    }

    println!();
}

// --- 4. Control Flow ---
fn control_flow() {
    println!("--- Control Flow ---");

    // if/else
    let number = 7;
    if number % 2 == 0 {
        println!("{number} is even");
    } else {
        println!("{number} is odd");
    }

    // if as expression
    let parity = if number % 2 == 0 { "even" } else { "odd" };
    println!("{number} is {parity}");

    // loop with break returning a value
    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter == 5 {
            break counter * 2;
        }
    };
    println!("loop result = {result}");

    // for range
    let sum: i32 = (1..=10).sum();
    println!("sum of 1..=10 = {sum}");

    // while let
    let mut stack = vec![1, 2, 3];
    print!("popping: ");
    while let Some(top) = stack.pop() {
        print!("{top} ");
    }
    println!("\n");
}

// --- 5. Collections ---
fn collections() {
    println!("--- Collections ---");

    // Vec
    let mut numbers = vec![3, 1, 4, 1, 5, 9];
    numbers.sort();
    numbers.dedup();
    println!("sorted & deduped: {numbers:?}");

    // HashMap
    use std::collections::HashMap;
    let mut scores: HashMap<&str, i32> = HashMap::new();
    scores.insert("Alice", 95);
    scores.insert("Bob", 87);
    scores.insert("Charlie", 92);

    for (name, score) in &scores {
        println!("{name}: {score}");
    }

    // Entry API
    scores.entry("Dave").or_insert(88);
    println!("Dave's score: {}", scores["Dave"]);

    // String
    let greeting = String::from("Hello, ");
    let name = String::from("Rust!");
    let message = greeting + &name; // greeting is moved
    println!("{message}");

    println!();
}

// --- 6. Error Handling ---
fn error_handling() {
    println!("--- Error Handling ---");

    // Result type
    match divide(10.0, 3.0) {
        Ok(result) => println!("10 / 3 = {result:.4}"),
        Err(e) => println!("Error: {e}"),
    }

    match divide(10.0, 0.0) {
        Ok(result) => println!("10 / 0 = {result}"),
        Err(e) => println!("Error: {e}"),
    }

    // Option type
    let names = vec!["Alice", "Bob", "Charlie"];
    println!("found: {:?}", find_name(&names, 'B'));
    println!("found: {:?}", find_name(&names, 'Z'));

    println!();
}

fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err(String::from("division by zero"))
    } else {
        Ok(a / b)
    }
}

fn find_name<'a>(names: &'a [&str], starts_with: char) -> Option<&'a str> {
    names.iter().find(|name| name.starts_with(starts_with)).copied()
}

// --- 7. Closures and Iterators ---
fn closures_and_iterators() {
    println!("--- Closures and Iterators ---");

    let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    // Map and filter
    let even_squares: Vec<i32> = numbers
        .iter()
        .filter(|&&x| x % 2 == 0)
        .map(|&x| x * x)
        .collect();
    println!("even squares: {even_squares:?}");

    // fold (reduce)
    let product: i32 = numbers.iter().fold(1, |acc, &x| acc * x);
    println!("product of all: {product}");

    // Closure capturing environment
    let threshold = 5;
    let above: Vec<&i32> = numbers.iter().filter(|&&x| x > threshold).collect();
    println!("above {threshold}: {above:?}");

    println!();
}

// ============================================
// Unit Tests
// ============================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rectangle_area() {
        let rect = Rectangle { width: 10.0, height: 5.0 };
        assert_eq!(rect.area(), 50.0);
    }

    #[test]
    fn test_rectangle_is_square() {
        let square = Rectangle { width: 5.0, height: 5.0 };
        assert!(square.is_square());

        let rect = Rectangle { width: 5.0, height: 10.0 };
        assert!(!rect.is_square());
    }

    #[test]
    fn test_shape_circle_area() {
        let circle = Shape::Circle(1.0);
        let area = circle.area();
        assert!((area - std::f64::consts::PI).abs() < 1e-10);
    }

    #[test]
    fn test_shape_triangle_area() {
        let tri = Shape::Triangle { base: 10.0, height: 5.0 };
        assert_eq!(tri.area(), 25.0);
    }

    #[test]
    fn test_divide_ok() {
        assert_eq!(divide(10.0, 2.0).unwrap(), 5.0);
    }

    #[test]
    fn test_divide_by_zero() {
        assert!(divide(10.0, 0.0).is_err());
    }

    #[test]
    fn test_find_name_found() {
        let names = vec!["Alice", "Bob", "Charlie"];
        assert_eq!(find_name(&names, 'B'), Some("Bob"));
    }

    #[test]
    fn test_find_name_not_found() {
        let names = vec!["Alice", "Bob", "Charlie"];
        assert_eq!(find_name(&names, 'Z'), None);
    }

    #[test]
    fn test_calculate_length() {
        let s = String::from("hello");
        assert_eq!(calculate_length(&s), 5);
    }
}
