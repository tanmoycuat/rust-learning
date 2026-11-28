use std::fs::{self, OpenOptions};
use std::io::Write;

const TASK_FILE: &str = "rust_tasks.txt";

#[derive(Debug, PartialEq)]
enum Command {
    Add(String),
    List,
    Clear,
}

fn parse_command(arguments: &[String]) -> Result<Command, String> {
    let command = arguments.get(1).map(String::as_str);

    match command {
        Some("add") if arguments.len() > 2 => Ok(Command::Add(arguments[2..].join(" "))),
        Some("add") => Err(String::from("usage: task_manager add <text>")),
        Some("list") if arguments.len() == 2 => Ok(Command::List),
        Some("clear") if arguments.len() == 2 => Ok(Command::Clear),
        Some("list") | Some("clear") => Err(String::from("list and clear take no arguments")),
        Some(other) => Err(format!("unknown command: {other}")),
        None => Err(String::from("usage: task_manager <add|list|clear>")),
    }
}

fn read_tasks() -> Result<Vec<String>, String> {
    match fs::read_to_string(TASK_FILE) {
        Ok(contents) => Ok(contents.lines().map(String::from).collect()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(format!("could not read {TASK_FILE}: {error}")),
    }
}

fn add_task(text: &str) -> Result<(), String> {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(TASK_FILE)
        .map_err(|error| format!("could not open {TASK_FILE}: {error}"))?;

    writeln!(file, "{text}").map_err(|error| format!("could not write {TASK_FILE}: {error}"))?;
    println!("Added: {text}");
    Ok(())
}

fn list_tasks() -> Result<(), String> {
    for (index, task) in read_tasks()?.iter().enumerate() {
        println!("{}. {task}", index + 1);
    }
    Ok(())
}

fn clear_tasks() -> Result<(), String> {
    match fs::remove_file(TASK_FILE) {
        Ok(()) => println!("Cleared all tasks."),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            println!("There were no tasks to clear.");
        }
        Err(error) => return Err(format!("could not clear {TASK_FILE}: {error}")),
    }
    Ok(())
}

fn run() -> Result<(), String> {
    let arguments: Vec<String> = std::env::args().collect();

    match parse_command(&arguments)? {
        Command::Add(text) => add_task(&text),
        Command::List => list_tasks(),
        Command::Clear => clear_tasks(),
    }
}

fn main() {
    if let Err(message) = run() {
        eprintln!("Error: {message}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_multiword_task() {
        let arguments = vec![
            String::from("task_manager"),
            String::from("add"),
            String::from("Learn"),
            String::from("Rust"),
        ];

        assert_eq!(
            parse_command(&arguments),
            Ok(Command::Add(String::from("Learn Rust")))
        );
    }

    #[test]
    fn rejects_add_without_text() {
        let arguments = vec![String::from("task_manager"), String::from("add")];
        assert!(parse_command(&arguments).is_err());
    }

    #[test]
    fn parses_list() {
        let arguments = vec![String::from("task_manager"), String::from("list")];
        assert_eq!(parse_command(&arguments), Ok(Command::List));
    }
}
