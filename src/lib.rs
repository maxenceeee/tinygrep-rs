use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader, IsTerminal, Read, StdinLock};
use std::path::Path;

const ERROR_MESSAGE: &str = "Not enough arguments. Use: tinygrep (content) (regex) or program | tinygrep (regex)";

pub enum ContentTypes {
    FILE(String),
    PIPES,
}

impl ContentTypes {
    pub fn parse_searched(args: &[String]) -> String {
        args.first().cloned().unwrap_or_default()
    }
}

fn search_line_with<'a>(content: &'a str, phrases: &[&str]) -> Vec<&'a str> {
    content
        .lines()
        .filter(|line| phrases.iter().any(|phrase| line.contains(phrase)))
        .collect()
}

fn read_file(file_path: &str) -> Result<String, io::Error> {
    let path = Path::new(file_path);
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    let mut content = String::new();
    for line in reader.lines() {
        content.push_str(&line?);
        content.push('\n');
    }

    Ok(content)
}

pub fn run(stdin: &mut StdinLock) {
    let args: Vec<String> = env::args().skip(1).collect();

    let (mode, phrases) = if Path::new(&args[0]).exists() {
        if args.len() < 2 {
            eprintln!("{}", ERROR_MESSAGE);
            return;
        }
        (ContentTypes::FILE(args[0].clone()), args[1..].to_vec())
    } else {
        (ContentTypes::PIPES, args)
    };

    let content = match mode {
        ContentTypes::PIPES => {
            if stdin.is_terminal() {
                eprintln!("{}", ERROR_MESSAGE);
                return;
            }

            let mut buffer = String::new();
            stdin.read_to_string(&mut buffer).expect("No input from stdin.");

            buffer
        },
        ContentTypes::FILE(file_path) => {
            match read_file(&file_path) {
                Ok(file_content) => file_content,
                Err(e) => {
                    eprintln!("Failed to read file {}: {}", file_path, e);
                    return;
                }
            }
        }
    };

    let phrases_ref: Vec<&str> = phrases.iter().map(|s| s.as_str()).collect();
    let lines = search_line_with(&content, &phrases_ref);

    for line in lines {
        println!("{}", line);
    }
}