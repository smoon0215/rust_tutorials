// Demonstrates use of the Vec (vector) data structure

fn main() {
    let mut numbers = vec![1, 2, 3]; // create a vector
    numbers.push(4);
    numbers.push(5);

    println!("Numbers: {:?}", numbers);

    println!("--- Iterating over vector ---");
    for n in &numbers {
        println!("Number: {}", n);
    }

    println!("Length = {}", numbers.len());
    println!("First element = {}", numbers[0]);

    // Remove last element
    if let Some(last) = numbers.pop() {
        println!("Popped value: {}", last);
    }

    println!("After pop: {:?}", numbers);
}
