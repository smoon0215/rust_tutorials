// Stretch challenge: Demonstrates struct and Option return type

struct Student {
    name: String,
    score: u8,
}

// Returns Some(score) if student found, otherwise None
fn find_student_score(name: &str) -> Option<u8> {
    let students = vec![
        Student { name: String::from("Alice"), score: 90 },
        Student { name: String::from("Bob"), score: 80 },
    ];

    for s in students {
        if s.name == name {
            return Some(s.score);
        }
    }
    None
}

fn main() {
    let names = ["Alice", "Charlie"];

    for name in names {
        match find_student_score(name) {
            Some(score) => println!("{}'s score is {}", name, score),
            None => println!("{} was not found.", name),
        }
    }
}
