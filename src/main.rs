use clap::Parser;
use regex::Regex;
use std::io::{self, BufRead, Write};
use std::process;

/// Sed
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// The sed expression (e.g., 's/find/replace/g')
    expression: String,

    /// Optional file to process (defaults to stdin if not provided)
    #[arg(required = false)]
    file: Option<String>,
}

fn main() {
    let args = Args::parse();

    // Parse the expression: s/pattern/replacement/flags
    let (pattern, replacement, global) = match parse_expression(&args.expression) {
        Ok(vals) => vals,
        Err(e) => {
            eprintln!("Error parsing expression: {}", e);
            process::exit(1);
        }
    };

    // Compile the regex
    let re = match Regex::new(&pattern) {
        Ok(re) => re,
        Err(e) => {
            eprintln!("Invalid regex pattern '{}': {}", pattern, e);
            process::exit(1);
        }
    };

    // Determine input source (File or Stdin)
    let input: Box<dyn BufRead> = match args.file {
        Some(path) => {
            let file = match std::fs::File::open(&path) {
                Ok(f) => f,
                Err(e) => {
                    eprintln!("Could not open file '{}': {}", path, e);
                    process::exit(1);
                }
            };
            Box::new(io::BufReader::new(file))
        }
        None => Box::new(io::BufReader::new(io::stdin())),
    };

    let mut stdout = io::stdout().lock();

    // Process lines
    for line_result in input.lines() {
        let line = match line_result {
            Ok(l) => l,
            Err(e) => {
                eprintln!("Error reading line: {}", e);
                continue;
            }
        };

        // Perform substitution
        let processed_line = if global {
            re.replace_all(&line, replacement.as_str())
        } else {
            re.replace(&line, replacement.as_str())
        };

        if let Err(e) = writeln!(stdout, "{}", processed_line) {
            eprintln!("Error writing to stdout: {}", e);
            process::exit(1);
        }
    }
}

/// Parses a basic sed substitution string: s/pattern/replace/g
fn parse_expression(expr: &str) -> Result<(String, String, bool), String> {
    // 1. Basic validation
    if !expr.starts_with("s/") {
        return Err("Expression must start with 's/'".to_string());
    }

    // 2. Split by separator (assumes '/' is the separator)
    // NOTE: Real sed allows different separators (e.g., s#foo#bar#).
    // This simple version strictly enforces '/'.
    let parts: Vec<&str> = expr.split('/').collect();

    // Valid formats:
    // s/find/replace/  (parts.len() == 4, last is empty)
    // s/find/replace   (parts.len() == 3)
    // s/find/replace/g (parts.len() == 4, last is "g")
    
    if parts.len() < 3 {
        return Err("Invalid expression format. Use 's/find/replace/flags'".to_string());
    }

    let pattern = parts[1].to_string();
    let replacement = parts[2].to_string();
    
    // Check flags
    let mut global = false;
    if parts.len() > 3 {
        let flags = parts[3];
        if flags.contains('g') {
            global = true;
        }
    }

    Ok((pattern, replacement, global))
}
