use std::env;
use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use csvq::{requote, CsvError, LineEnding};

const USAGE: &str = "\
csvq - re-quote CSV fields to RFC 4180

usage: csvq <input.csv> [--out <path>] [--lf] [--strict]

  --out <path>   write to <path> instead of stdout
  --lf           separate records with LF instead of CRLF
  --strict       reject bare quotes inside unquoted fields
  -h, --help     print this message
  -V, --version  print the version
";

/// Anything that can stop a run after the arguments were accepted.
#[derive(Debug)]
enum RunError {
    Io(io::Error),
    Csv(CsvError),
}

impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RunError::Io(err) => write!(f, "{}", err),
            RunError::Csv(err) => write!(f, "{}", err),
        }
    }
}

impl std::error::Error for RunError {}

struct Options {
    input: PathBuf,
    out: Option<PathBuf>,
    ending: LineEnding,
    strict: bool,
}

enum Action {
    Run(Options),
    Help,
    Version,
}

fn parse_args(args: Vec<String>) -> Result<Action, String> {
    let mut input: Option<PathBuf> = None;
    let mut out: Option<PathBuf> = None;
    let mut ending = LineEnding::CrLf;
    let mut strict = false;
    let mut args = args.into_iter();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(Action::Help),
            "-V" | "--version" => return Ok(Action::Version),
            "--lf" => ending = LineEnding::Lf,
            "--strict" => strict = true,
            "--out" => {
                let value = args.next().ok_or("--out needs a path")?;
                out = Some(PathBuf::from(value));
            }
            other if other.starts_with("--out=") => {
                out = Some(PathBuf::from(&other["--out=".len()..]));
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown flag {}", other));
            }
            other => {
                if input.is_some() {
                    return Err(format!("unexpected argument {}", other));
                }
                input = Some(PathBuf::from(other));
            }
        }
    }

    let input = input.ok_or("missing input file")?;
    Ok(Action::Run(Options {
        input,
        out,
        ending,
        strict,
    }))
}

fn run(options: &Options) -> Result<(), RunError> {
    let raw = fs::read_to_string(&options.input).map_err(RunError::Io)?;
    let fixed = requote(&raw, options.ending, options.strict).map_err(RunError::Csv)?;
    match &options.out {
        Some(path) => fs::write(path, fixed).map_err(RunError::Io),
        None => io::stdout()
            .write_all(fixed.as_bytes())
            .map_err(RunError::Io),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match parse_args(args) {
        Ok(Action::Help) => {
            print!("{}", USAGE);
            ExitCode::SUCCESS
        }
        Ok(Action::Version) => {
            println!("csvq {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Ok(Action::Run(options)) => match run(&options) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err @ RunError::Csv(_)) => {
                eprintln!("csvq: {}", err);
                ExitCode::from(3)
            }
            Err(err) => {
                eprintln!("csvq: {}", err);
                ExitCode::from(1)
            }
        },
        Err(message) => {
            eprintln!("csvq: {}", message);
            eprintln!("try `csvq --help`");
            ExitCode::from(2)
        }
    }
}
