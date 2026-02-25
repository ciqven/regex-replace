use std::io::{Read, Write};
use regex::Regex;
use clap::Parser;


#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Args {
    /// Pattern to replace
    pattern: String,

    /// Replacement string (replaces with nothing if omitted)
    replacement: Option<String>,
}


fn read_all_from_stdin() -> String {
    let stdin = std::io::stdin();
    let mut buffer = Vec::new();
    let mut lock = stdin.lock();

    if lock.read_to_end(&mut buffer).is_err() {
        return String::new();
    }
    return String::from_utf8(buffer).unwrap_or(String::new());
}

fn write_all_to_stdout(data: &str) {
    if std::io::stdout().write_all(data.as_bytes()).is_err() {
        eprintln!("Unable to write to stdout");
    }
}

fn regex_replace(pattern: &str, replacer: &str, input: &str) -> String {
    let regex = Regex::new(pattern).expect("Invalid regex provided");
    regex.replace_all(input, replacer).into_owned().to_owned()
}

fn main() {
    let args = Args::parse();

    let pattern = args.pattern;
    let replacement = args.replacement.unwrap_or(String::new());
    let input = read_all_from_stdin();


    let output = regex_replace(&pattern, &replacement, &input);
    
    write_all_to_stdout(&output);
}
