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
  -w, --width N        column budget for output lines (default 72)
  -h, --help           show this message

Reads standard input when the file is - or omitted.";

enum Source {
    Stdin,
    File(PathBuf),
}

struct Config {
    source: Source,
    width: usize,
}

enum Parsed {
    Run(Config),
    Help,
}

fn parse_args(args: &[String]) -> Result<Parsed, String> {
    let mut source = Source::Stdin;
    let mut width = 72usize;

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
            "-" => source = Source::Stdin,
            other if other.starts_with('-') => {
                return Err(format!("unknown flag: {other}"));
            }
            other => source = Source::File(PathBuf::from(other)),
        }
        index += 1;
    }

    Ok(Parsed::Run(Config { source, width }))
}

fn run(config: &Config) -> io::Result<()> {
    let options = WrapOptions::new(config.width)
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidInput, err.to_string()))?;

    let reader: Box<dyn BufRead> = match &config.source {
        Source::Stdin => Box::new(BufReader::new(io::stdin().lock())),
        Source::File(path) => Box::new(BufReader::new(File::open(path)?)),
    };
    let mut writer = BufWriter::new(io::stdout().lock());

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
