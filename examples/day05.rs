fn parse_grade(text: &str) -> Result<u32, String> {
    let score = text
        .parse::<u32>()
        .map_err(|_| String::from("score must be a whole number"))?;

    if score <= 100 {
        Ok(score)
    } else {
        Err(String::from("score must be at most 100"))
    }
}

fn average(values: &[u32]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }

    Some(values.iter().sum::<u32>() as f64 / values.len() as f64)
}

fn main() {
    let inputs = ["84", "many", "92"];
    let mut grades = Vec::new();

    for input in inputs {
        match parse_grade(input) {
            Ok(score) => {
                println!("Score {score} accepted.");
                grades.push(score);
            }
            Err(message) => println!("Could not use \"{input}\": {message}"),
        }
    }

    if let Some(result) = average(&grades) {
        println!("Average: {result:.1}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_grade() {
        assert_eq!(parse_grade("84"), Ok(84));
    }

    #[test]
    fn rejects_out_of_range_grade() {
        assert!(parse_grade("101").is_err());
    }

    #[test]
    fn average_of_no_grades_is_none() {
        assert_eq!(average(&[]), None);
    }
}
