fn character_count(text: &str) -> usize {
    text.chars().count()
}

fn first_character(text: &str) -> Option<char> {
    text.chars().next()
}

fn record_visit(visits: &mut u32) {
    *visits += 1;
}

fn main() {
    let sentence = String::from("Learning Rust");

    println!(
        "\"{sentence}\" has {} characters",
        character_count(&sentence)
    );

    if let Some(letter) = first_character(&sentence) {
        println!("First letter: {letter}");
    }

    let mut visits = 0;
    record_visit(&mut visits);
    println!("Visits after recording one: {visits}");
}
