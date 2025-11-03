// Demonstrates mutable and immutable variables in Rust

fn main() {
    // Immutable variable (cannot be changed)
    let x = 10;
    println!("x = {}", x);

    // Mutable variable (can be changed)
    let mut y = 5;
    println!("y before change = {}", y);

    y += 10; // allowed because y is mutable
    println!("y after change = {}", y);

    // Shadowing: reusing a variable name with a new value/type
    let x = x + 5;
    println!("x after shadowing = {}", x);
}

