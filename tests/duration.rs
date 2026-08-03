use std::time::Duration;

use ptimeout::parse_duration;

#[test]
fn plain_seconds() {
    assert_eq!(parse_duration("5").unwrap(), Duration::from_secs(5));
}

#[test]
fn suffix_seconds() {
    assert_eq!(parse_duration("5s").unwrap(), Duration::from_secs(5));
}

#[test]
fn milliseconds() {
    assert_eq!(parse_duration("250ms").unwrap(), Duration::from_millis(250));
}

#[test]
fn fractional_seconds() {
    assert_eq!(parse_duration("0.5s").unwrap(), Duration::from_millis(500));
}

#[test]
fn minutes_and_hours() {
    assert_eq!(parse_duration("2m").unwrap(), Duration::from_secs(120));
    assert_eq!(parse_duration("1h").unwrap(), Duration::from_secs(3600));
}

#[test]
fn surrounding_space_is_ignored() {
    assert_eq!(parse_duration("  3s ").unwrap(), Duration::from_secs(3));
}

#[test]
fn zero_is_rejected() {
    assert!(parse_duration("0s").is_err());
}

#[test]
fn unknown_unit_is_rejected() {
    assert!(parse_duration("5d").is_err());
}

#[test]
fn empty_input_is_rejected() {
    assert!(parse_duration("   ").is_err());
}
