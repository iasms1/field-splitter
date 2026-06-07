use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use fsplit::parse_records;

struct Config {
    path: PathBuf,
    delim: char,
}

fn parse_delim(value: &str) -> Result<char, String> {
    let mut chars = value.chars();
    let delim = chars.next().ok_or("delimiter must be one character")?;
    if chars.next().is_some() {
        return Err("delimiter must be one character".to_string());
    }
    if delim == '\n' || delim == '\r' || delim == '"' {
        return Err("delimiter cannot be newline or quote".to_string());
    }
    Ok(delim)
}

fn parse_args(args: &[String]) -> Result<Config, String> {
    let mut path = None;
    let mut delim = ',';
    let mut index = 0;
    while index < args.len() {
        let arg = &args[index];
        if arg == "--delim" {
            index += 1;
            let value = args.get(index).ok_or("--delim needs a value")?;
            delim = parse_delim(value)?;
        } else if let Some(value) = arg.strip_prefix("--delim=") {
            delim = parse_delim(value)?;
        } else if arg.starts_with('-') {
            return Err(format!("unknown option: {arg}"));
        } else if path.is_none() {
            path = Some(PathBuf::from(arg));
        } else {
            return Err("only one input file is supported".to_string());
        }
        index += 1;
    }
    let path = path.ok_or("usage: fsplit <file> [--delim CHAR]")?;
    Ok(Config { path, delim })
}

fn escape_field(field: &str) -> String {
    let mut out = String::new();
    for ch in field.chars() {
        match ch {
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            _ => out.push(ch),
        }
    }
    out
}

fn run(args: &[String]) -> Result<(), String> {
    let config = parse_args(args)?;
    let text = fs::read_to_string(&config.path)
        .map_err(|err| format!("{}: {err}", config.path.display()))?;
    let records = parse_records(&text, config.delim).map_err(|err| err.to_string())?;
    for record in records {
        let fields: Vec<String> = record.iter().map(|field| escape_field(field)).collect();
        println!("{}", fields.join("\t"));
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("fsplit: {err}");
            ExitCode::from(2)
        }
    }
}
