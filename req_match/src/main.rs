// Demonstrates the match keyword for pattern matching

fn main() {
    let number = 3;

    println!("--- Matching numbers ---");
    match number {
        1 => println!("One"),
        2 => println!("Two"),
        3 | 4 => println!("Three or Four"),
        _ => println!("Something else"),
    }

    println!("--- Matching strings ---");
    let language = "Rust";

    match language {
        "Rust" => println!("Safe and fast!"),
        "C" => println!("Classic systems language"),
        "Python" => println!("High-level and easy"),
        _ => println!("Unknown language"),
    }

    println!("--- Matching with conditions ---");
    let age = 17;
    match age {
        0..=12 => println!("Child"),
        13..=19 => println!("Teen"),
        _ => println!("Adult"),
    }
}

