// Demonstrates functions, ownership, and borrowing

fn main() {
    let s = String::from("Rust");
    takes_ownership(s); // moves ownership into the function

    let n = 10;
    makes_copy(n); // integers implement Copy, so ownership not moved
    println!("n is still accessible: {}", n);

    let s2 = String::from("Borrow me");
    borrow_string(&s2); // borrowing (no ownership transfer)
    println!("After borrowing: {}", s2);
}

fn takes_ownership(some_string: String) {
    println!("Took ownership of '{}'", some_string);
    // some_string is dropped here
}

fn makes_copy(some_integer: i32) {
    println!("Made a copy of {}", some_integer);
}

fn borrow_string(s: &String) {
    println!("Borrowed '{}'", s);
}
