// Demonstrates loop, while, and for loops in Rust

fn main() {
    println!("--- loop ---");
    let mut count = 0;

    loop {
        println!("loop count: {}", count);
        count += 1;

        if count == 3 {
            break; // exits the loop
        }
    }

    println!("--- while ---");
    let mut n = 0;
    while n < 3 {
        println!("while count: {}", n);
        n += 1;
    }

    println!("--- for ---");
    for i in 0..3 {
        println!("for count: {}", i);
    }
}

