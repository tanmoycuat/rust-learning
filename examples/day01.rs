fn progress(completed: u32, total: u32) -> u32 {
    completed * 100 / total
}

fn main() {
    let name = "Ada";
    let days = 7;
    let completed = 1;

    println!("Hello, {name}!");
    println!("Rust learning plan: {days} days");
    println!(
        "You completed day {completed}. Progress: {}%",
        progress(completed, days)
    );
}
