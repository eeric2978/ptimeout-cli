use std::env;
use std::process::{Command, ExitCode, Stdio};
use std::time::Duration;

use ptimeout::{parse_duration, run_with_timeout, Outcome, INTERNAL_EXIT, USAGE_EXIT};

const USAGE: &str = "usage: ptimeout [options] <duration> -- <command> [args...]";

const HELP: &str = "\
options:
  -t, --timeout <dur>  wall-clock budget (default 10s)
      --poll <dur>     status check interval (default 20ms)
  -q, --quiet          drop child output and runner notes
  -h, --help           print this text
  -V, --version        print the version

durations accept plain seconds or an ms, s, m, h suffix.";

struct Options {
    timeout: Duration,
    poll: Duration,
    quiet: bool,
    command: Vec<String>,
}

fn parse_args(args: Vec<String>) -> Result<Options, String> {
    let mut timeout = Duration::from_secs(10);
    let mut poll = Duration::from_millis(20);
    let mut quiet = false;
    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "-q" | "--quiet" => quiet = true,
            "-t" | "--timeout" => {
                let raw = iter.next().ok_or_else(|| "--timeout needs a value".to_string())?;
                timeout = parse_duration(&raw)?;
            }
            "--poll" => {
                let raw = iter.next().ok_or_else(|| "--poll needs a value".to_string())?;
                poll = parse_duration(&raw)?;
            }
            "--" => {
                let rest: Vec<String> = iter.collect();
                if rest.is_empty() {
                    return Err("no command after --".to_string());
                }
                return Ok(Options { timeout, poll, quiet, command: rest });
            }
            other if other.starts_with('-') && other.len() > 1 => {
                return Err(format!("unknown flag {other:?}"));
            }
            other => {
                timeout = parse_duration(other)?;
                let mut rest: Vec<String> = iter.collect();
                if rest.first().map(String::as_str) == Some("--") {
                    rest.remove(0);
                }
                if rest.is_empty() {
                    return Err("no command given".to_string());
                }
                return Ok(Options { timeout, poll, quiet, command: rest });
            }
        }
    }
    Err("no command given".to_string())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("{USAGE}\n\n{HELP}");
        return ExitCode::SUCCESS;
    }
    if args.iter().any(|a| a == "-V" || a == "--version") {
        println!("ptimeout {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }

    let options = match parse_args(args) {
        Ok(options) => options,
        Err(message) => {
            eprintln!("ptimeout: {message}");
            eprintln!("{USAGE}");
            return ExitCode::from(USAGE_EXIT as u8);
        }
    };

    let mut command = Command::new(&options.command[0]);
    command.args(&options.command[1..]);
    if options.quiet {
        command.stdout(Stdio::null()).stderr(Stdio::null());
    }

    let outcome = match run_with_timeout(&mut command, options.timeout, options.poll) {
        Ok(outcome) => outcome,
        Err(err) => {
            eprintln!("ptimeout: could not run {:?}: {err}", options.command[0]);
            return ExitCode::from(INTERNAL_EXIT as u8);
        }
    };

    if !options.quiet {
        match &outcome {
            Outcome::TimedOut => eprintln!("ptimeout: killed after {:?}", options.timeout),
            Outcome::Exited(status) => eprintln!("ptimeout: finished with {status}"),
        }
    }

    ExitCode::from(outcome.exit_code().clamp(0, 255) as u8)
}
