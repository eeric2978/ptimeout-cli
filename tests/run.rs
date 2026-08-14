use std::process::Command;
use std::time::{Duration, Instant};

use ptimeout::{run_with_timeout, Outcome, TIMEOUT_EXIT};

fn shell(script: &str) -> Command {
    let mut command = Command::new("sh");
    command.arg("-c").arg(script);
    command
}

#[test]
fn success_is_reported() {
    let mut command = shell("exit 0");
    let outcome = run_with_timeout(&mut command, Duration::from_secs(5), Duration::from_millis(10))
        .expect("runner failed");
    match outcome {
        Outcome::Exited(status) => assert!(status.success()),
        Outcome::TimedOut => panic!("unexpected timeout"),
    }
}

#[test]
fn failure_code_passes_through() {
    let mut command = shell("exit 3");
    let outcome = run_with_timeout(&mut command, Duration::from_secs(5), Duration::from_millis(10))
        .expect("runner failed");
    assert_eq!(outcome.exit_code(), 3);
}

#[test]
fn slow_child_is_killed() {
    let mut command = shell("sleep 5");
    let started = Instant::now();
    let outcome = run_with_timeout(&mut command, Duration::from_millis(150), Duration::from_millis(10))
        .expect("runner failed");
    assert!(matches!(outcome, Outcome::TimedOut));
    assert_eq!(outcome.exit_code(), TIMEOUT_EXIT);
    assert!(started.elapsed() < Duration::from_secs(3));
}
