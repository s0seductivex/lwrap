//! `lwrap` command line front end: buffered read, wrap, buffered write.

use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use lwrap::wrap::{wrap_line, WrapOptions};

const USAGE: &str = "\
usage: lwrap <file|-> [options]

options:
  -w, --width N          column budget for output lines (default 72)
      --break-long-words split words wider than the budget
  -o, --output FILE      write wrapped text to FILE instead of stdout
  -h, --help             show this message

Reads standard input when the file is - or omitted.";

enum Source {
    Stdin,
    File(PathBuf),
}

struct Config {
    source: Source,
    output: Option<PathBuf>,
    width: usize,
    break_long_words: bool,
}

enum Parsed {
    Run(Config),
    Help,
}

fn parse_args(args: &[String]) -> Result<Parsed, String> {
    let mut source = Source::Stdin;
    let mut output = None;
    let mut width = 72usize;
    let mut break_long_words = false;

    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        match arg {
            "-h" | "--help" => return Ok(Parsed::Help),
            "-w" | "--width" => {
                index += 1;
                let raw = args.get(index).ok_or("--width needs a value")?;
                width = raw
                    .parse::<usize>()
                    .map_err(|_| format!("invalid width: {raw}"))?;
            }
            "--break-long-words" => break_long_words = true,
            "-o" | "--output" => {
                index += 1;
                let raw = args.get(index).ok_or("--output needs a path")?;
                output = Some(PathBuf::from(raw));
            }
            "-" => source = Source::Stdin,
            other if other.starts_with('-') => {
                return Err(format!("unknown flag: {other}"));
            }
            other => source = Source::File(PathBuf::from(other)),
        }
        index += 1;
    }

    Ok(Parsed::Run(Config { source, output, width, break_long_words }))
}

fn run(config: &Config) -> io::Result<()> {
    let options = WrapOptions::new(config.width)
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidInput, err.to_string()))?
        .with_break_long_words(config.break_long_words);

    let reader: Box<dyn BufRead> = match &config.source {
        Source::Stdin => Box::new(BufReader::new(io::stdin().lock())),
        Source::File(path) => Box::new(BufReader::new(File::open(path)?)),
    };
    let mut writer: Box<dyn Write> = match &config.output {
        Some(path) => Box::new(BufWriter::new(File::create(path)?)),
        None => Box::new(BufWriter::new(io::stdout().lock())),
    };

    for line in reader.lines() {
        let line = line?;
        for wrapped in wrap_line(&line, &options) {
            writeln!(writer, "{wrapped}")?;
        }
    }
    writer.flush()
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match parse_args(&args) {
        Ok(Parsed::Help) => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Ok(Parsed::Run(config)) => match run(&config) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("lwrap: {err}");
                ExitCode::from(2)
            }
        },
        Err(message) => {
            eprintln!("lwrap: {message}");
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
