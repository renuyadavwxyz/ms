//! Port of the original `src/format.test.ts`.

// Inputs are written exactly as in the JavaScript tests, e.g. `-1 * 60 * 1000`.
#![allow(clippy::neg_multiply, clippy::identity_op)]

use ms::{format, format_duration, format_long, Error};
use std::time::Duration;

fn long(n: f64) -> String {
    format_long(n).unwrap()
}

fn short(n: f64) -> String {
    format(n).unwrap()
}

#[test]
fn long_should_support_milliseconds() {
    assert_eq!(long(500.0), "500 ms");
    assert_eq!(long(-500.0), "-500 ms");
}

#[test]
fn long_should_support_seconds() {
    assert_eq!(long(1000.0), "1 second");
    assert_eq!(long(1200.0), "1 second");
    assert_eq!(long(10000.0), "10 seconds");
    assert_eq!(long(-1000.0), "-1 second");
    assert_eq!(long(-1200.0), "-1 second");
    assert_eq!(long(-10000.0), "-10 seconds");
}

#[test]
fn long_should_support_minutes() {
    assert_eq!(long(60.0 * 1000.0), "1 minute");
    assert_eq!(long(60.0 * 1200.0), "1 minute");
    assert_eq!(long(60.0 * 10000.0), "10 minutes");
    assert_eq!(long(-1.0 * 60.0 * 1000.0), "-1 minute");
    assert_eq!(long(-1.0 * 60.0 * 1200.0), "-1 minute");
    assert_eq!(long(-1.0 * 60.0 * 10000.0), "-10 minutes");
}

#[test]
fn long_should_support_hours() {
    assert_eq!(long(60.0 * 60.0 * 1000.0), "1 hour");
    assert_eq!(long(60.0 * 60.0 * 1200.0), "1 hour");
    assert_eq!(long(60.0 * 60.0 * 10000.0), "10 hours");
    assert_eq!(long(-1.0 * 60.0 * 60.0 * 1000.0), "-1 hour");
    assert_eq!(long(-1.0 * 60.0 * 60.0 * 1200.0), "-1 hour");
    assert_eq!(long(-1.0 * 60.0 * 60.0 * 10000.0), "-10 hours");
}

#[test]
fn long_should_support_days() {
    assert_eq!(long(1.0 * 24.0 * 60.0 * 60.0 * 1000.0), "1 day");
    assert_eq!(long(1.0 * 24.0 * 60.0 * 60.0 * 1200.0), "1 day");
    assert_eq!(long(6.0 * 24.0 * 60.0 * 60.0 * 1000.0), "6 days");
    assert_eq!(long(-1.0 * 1.0 * 24.0 * 60.0 * 60.0 * 1000.0), "-1 day");
    assert_eq!(long(-1.0 * 1.0 * 24.0 * 60.0 * 60.0 * 1200.0), "-1 day");
    assert_eq!(long(-1.0 * 6.0 * 24.0 * 60.0 * 60.0 * 1000.0), "-6 days");
}

#[test]
fn long_should_support_weeks() {
    assert_eq!(long(1.0 * 7.0 * 24.0 * 60.0 * 60.0 * 1000.0), "1 week");
    assert_eq!(long(2.0 * 7.0 * 24.0 * 60.0 * 60.0 * 1000.0), "2 weeks");
    assert_eq!(
        long(-1.0 * 1.0 * 7.0 * 24.0 * 60.0 * 60.0 * 1000.0),
        "-1 week"
    );
    assert_eq!(
        long(-1.0 * 2.0 * 7.0 * 24.0 * 60.0 * 60.0 * 1000.0),
        "-2 weeks"
    );
}

#[test]
fn long_should_support_months() {
    assert_eq!(long(30.4375 * 24.0 * 60.0 * 60.0 * 1000.0), "1 month");
    assert_eq!(long(30.4375 * 24.0 * 60.0 * 60.0 * 1200.0), "1 month");
    assert_eq!(long(30.4375 * 24.0 * 60.0 * 60.0 * 10000.0), "10 months");
    assert_eq!(
        long(-1.0 * 30.4375 * 24.0 * 60.0 * 60.0 * 1000.0),
        "-1 month"
    );
    assert_eq!(
        long(-1.0 * 30.4375 * 24.0 * 60.0 * 60.0 * 1200.0),
        "-1 month"
    );
    assert_eq!(
        long(-1.0 * 30.4375 * 24.0 * 60.0 * 60.0 * 10000.0),
        "-10 months"
    );
}

#[test]
fn long_should_support_years() {
    assert_eq!(long(365.25 * 24.0 * 60.0 * 60.0 * 1000.0 + 1.0), "1 year");
    assert_eq!(long(365.25 * 24.0 * 60.0 * 60.0 * 1200.0 + 1.0), "1 year");
    assert_eq!(
        long(365.25 * 24.0 * 60.0 * 60.0 * 10000.0 + 1.0),
        "10 years"
    );
    assert_eq!(
        long(-1.0 * 365.25 * 24.0 * 60.0 * 60.0 * 1000.0 - 1.0),
        "-1 year"
    );
    assert_eq!(
        long(-1.0 * 365.25 * 24.0 * 60.0 * 60.0 * 1200.0 - 1.0),
        "-1 year"
    );
    assert_eq!(
        long(-1.0 * 365.25 * 24.0 * 60.0 * 60.0 * 10000.0 - 1.0),
        "-10 years"
    );
}

#[test]
fn long_should_round() {
    assert_eq!(long(234234234.0), "3 days");
    assert_eq!(long(-234234234.0), "-3 days");
}

#[test]
fn short_should_support_milliseconds() {
    assert_eq!(short(500.0), "500ms");
    assert_eq!(short(-500.0), "-500ms");
    assert_eq!(short(0.5), "0.5ms");
    assert_eq!(short(0.0), "0ms");
    assert_eq!(short(-0.0), "0ms");
}

#[test]
fn short_should_support_seconds() {
    assert_eq!(short(1000.0), "1s");
    assert_eq!(short(10000.0), "10s");
    assert_eq!(short(-1000.0), "-1s");
    assert_eq!(short(-10000.0), "-10s");
}

#[test]
fn short_should_support_minutes() {
    assert_eq!(short(60.0 * 1000.0), "1m");
    assert_eq!(short(60.0 * 10000.0), "10m");
    assert_eq!(short(-1.0 * 60.0 * 1000.0), "-1m");
    assert_eq!(short(-1.0 * 60.0 * 10000.0), "-10m");
}

#[test]
fn short_should_support_hours() {
    assert_eq!(short(60.0 * 60.0 * 1000.0), "1h");
    assert_eq!(short(60.0 * 60.0 * 10000.0), "10h");
    assert_eq!(short(-1.0 * 60.0 * 60.0 * 1000.0), "-1h");
    assert_eq!(short(-1.0 * 60.0 * 60.0 * 10000.0), "-10h");
}

#[test]
fn short_should_support_days() {
    assert_eq!(short(24.0 * 60.0 * 60.0 * 1000.0), "1d");
    assert_eq!(short(24.0 * 60.0 * 60.0 * 6000.0), "6d");
    assert_eq!(short(-1.0 * 24.0 * 60.0 * 60.0 * 1000.0), "-1d");
    assert_eq!(short(-1.0 * 24.0 * 60.0 * 60.0 * 6000.0), "-6d");
}

#[test]
fn short_should_support_weeks() {
    assert_eq!(short(1.0 * 7.0 * 24.0 * 60.0 * 60.0 * 1000.0), "1w");
    assert_eq!(short(2.0 * 7.0 * 24.0 * 60.0 * 60.0 * 1000.0), "2w");
    assert_eq!(short(-1.0 * 1.0 * 7.0 * 24.0 * 60.0 * 60.0 * 1000.0), "-1w");
    assert_eq!(short(-1.0 * 2.0 * 7.0 * 24.0 * 60.0 * 60.0 * 1000.0), "-2w");
}

#[test]
fn short_should_support_months() {
    assert_eq!(short(30.4375 * 24.0 * 60.0 * 60.0 * 1000.0), "1mo");
    assert_eq!(short(30.4375 * 24.0 * 60.0 * 60.0 * 1200.0), "1mo");
    assert_eq!(short(30.4375 * 24.0 * 60.0 * 60.0 * 10000.0), "10mo");
    assert_eq!(short(-1.0 * 30.4375 * 24.0 * 60.0 * 60.0 * 1000.0), "-1mo");
    assert_eq!(short(-1.0 * 30.4375 * 24.0 * 60.0 * 60.0 * 1200.0), "-1mo");
    assert_eq!(
        short(-1.0 * 30.4375 * 24.0 * 60.0 * 60.0 * 10000.0),
        "-10mo"
    );
}

#[test]
fn short_should_support_years() {
    assert_eq!(short(365.25 * 24.0 * 60.0 * 60.0 * 1000.0 + 1.0), "1y");
    assert_eq!(short(365.25 * 24.0 * 60.0 * 60.0 * 1200.0 + 1.0), "1y");
    assert_eq!(short(365.25 * 24.0 * 60.0 * 60.0 * 10000.0 + 1.0), "10y");
    assert_eq!(
        short(-1.0 * 365.25 * 24.0 * 60.0 * 60.0 * 1000.0 - 1.0),
        "-1y"
    );
    assert_eq!(
        short(-1.0 * 365.25 * 24.0 * 60.0 * 60.0 * 1200.0 - 1.0),
        "-1y"
    );
    assert_eq!(
        short(-1.0 * 365.25 * 24.0 * 60.0 * 60.0 * 10000.0 - 1.0),
        "-10y"
    );
}

#[test]
fn short_should_round() {
    assert_eq!(short(234234234.0), "3d");
    assert_eq!(short(-234234234.0), "-3d");
}

#[test]
fn should_round_halves_like_javascript() {
    // Math.round(-2.5) === -2 in JavaScript.
    assert_eq!(short(-2500.0), "-2s");
    assert_eq!(short(2500.0), "3s");
}

#[test]
fn should_error_on_non_finite_numbers() {
    for n in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(format(n), Err(Error::NonFinite(_))));
        assert!(matches!(format_long(n), Err(Error::NonFinite(_))));
    }
}

#[test]
fn should_format_durations() {
    assert_eq!(format_duration(Duration::from_millis(500), false), "500ms");
    assert_eq!(format_duration(Duration::from_secs(3600), false), "1h");
    assert_eq!(
        format_duration(Duration::from_secs(3 * 86400), true),
        "3 days"
    );
}
