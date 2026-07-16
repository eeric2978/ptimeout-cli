//! Wall-clock timeout helpers for the ptimeout CLI.
//!
//! Everything here is std-only so the crate builds without a network
//! round trip and without extra dependencies.

use std::process::ExitStatus;
use std::time::Duration;

/// Exit code reported when the child had to be killed.
pub const TIMEOUT_EXIT: i32 = 124;
/// Exit code reported when the runner itself fails.
pub const INTERNAL_EXIT: i32 = 125;
/// Exit code reported for a malformed invocation.
pub const USAGE_EXIT: i32 = 2;

/// What happened to the child process.
#[derive(Debug)]
pub enum Outcome {
    /// The child finished on its own.
    Exited(ExitStatus),
    /// The budget ran out and the child was killed.
    TimedOut,
}

impl Outcome {
    /// Exit code the CLI should return for this outcome.
    pub fn exit_code(&self) -> i32 {
        match self {
            Outcome::Exited(status) => status.code().unwrap_or(128),
            Outcome::TimedOut => TIMEOUT_EXIT,
        }
    }
}

/// Parse a duration such as `5`, `250ms`, `0.5s`, `2m` or `1h`.
pub fn parse_duration(raw: &str) -> Result<Duration, String> {
    let text = raw.trim();
    if text.is_empty() {
        return Err("duration is empty".to_string());
    }
    let split = text
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(text.len());
    let (number, unit) = text.split_at(split);
    if number.is_empty() {
        return Err(format!("missing number in {raw:?}"));
    }
    let value: f64 = number
        .parse()
        .map_err(|_| format!("bad number {number:?}"))?;
    if !value.is_finite() || value < 0.0 {
        return Err(format!("bad duration {raw:?}"));
    }
    let scale = match unit {
        "" | "s" => 1.0,
        "ms" => 0.001,
        "m" => 60.0,
        "h" => 3600.0,
        other => return Err(format!("unknown unit {other:?}")),
    };
    let seconds = value * scale;
    if seconds <= 0.0 {
        return Err("timeout must be greater than zero".to_string());
    }
    Ok(Duration::from_secs_f64(seconds))
}
