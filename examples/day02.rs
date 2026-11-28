fn main() {
    let secret = 5;
    let guesses = [2, 4, 5, 8];
    let mut attempts = 0;

    for guess in guesses {
        attempts += 1;

        if guess < secret {
            println!("{guess} is too low.");
        } else if guess > secret {
            println!("{guess} is too high.");
        } else {
            println!("{guess} is correct!");
            break;
        }
    }

    println!("Found it in {attempts} attempts.");
}
