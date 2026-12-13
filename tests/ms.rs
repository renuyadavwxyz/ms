//! Port of the original `src/index.test.ts`, which tests the `ms()` entry

// Inputs are written exactly as in the JavaScript tests, e.g. `-1 * 60 * 1000`.
#![allow(clippy::neg_multiply, clippy::identity_op)]
//! point that both parses and formats.

use ms::{ms, ms_with, parse_duration, Error, Options, StringValue};
use std::time::Duration;

const LONG: Options = Options { long: true };

#[test]
fn ms_string_parses() {
    assert_eq!(ms("100").unwrap(), 100.0);
    assert_eq!(ms("1m").unwrap(), 60000.0);
    assert_eq!(ms("1h").unwrap(), 3600000.0);
    assert_eq!(ms("2d").unwrap(), 172800000.0);
    assert_eq!(ms("3w").unwrap(), 1814400000.0);
    assert_eq!(ms("1s").unwrap(), 1000.0);
    assert_eq!(ms("100ms").unwrap(), 100.0);
    assert_eq!(ms("1y").unwrap(), 31557600000.0);
    assert_eq!(ms("1.5h").unwrap(), 5400000.0);
    assert_eq!(ms("1   s").unwrap(), 1000.0);
    assert_eq!(ms("1.5H").unwrap(), 5400000.0);
    assert_eq!(ms(".5ms").unwrap(), 0.5);
    assert_eq!(ms("-100ms").unwrap(), -100.0);
    assert_eq!(ms("-1.5h").unwrap(), -5400000.0);
    assert_eq!(ms("-10.5h").unwrap(), -37800000.0);
    assert_eq!(ms("-.5h").unwrap(), -1800000.0);
}

#[test]
fn ms_long_string_parses() {
    assert_eq!(ms("53 milliseconds").unwrap(), 53.0);
    assert_eq!(ms("17 msecs").unwrap(), 17.0);
    assert_eq!(ms("1 sec").unwrap(), 1000.0);
    assert_eq!(ms("1 min").unwrap(), 60000.0);
    assert_eq!(ms("1 hr").unwrap(), 3600000.0);
    assert_eq!(ms("2 days").unwrap(), 172800000.0);
    assert_eq!(ms("1 week").unwrap(), 604800000.0);
    assert_eq!(ms("1 year").unwrap(), 31557600000.0);
    assert_eq!(ms("1.5 hours").unwrap(), 5400000.0);
    assert_eq!(ms("-100 milliseconds").unwrap(), -100.0);
    assert_eq!(ms("-1.5 hours").unwrap(), -5400000.0);
    assert_eq!(ms("-.5 hr").unwrap(), -1800000.0);
}

#[test]
fn ms_string_errors_if_invalid() {
    for s in ["☃", "10-.5", "ms"] {
        assert!(matches!(ms(s), Err(Error::InvalidFormat(_))));
    }
    assert!(matches!(ms(""), Err(Error::InvalidLength(_))));
}

#[test]
fn ms_accepts_owned_strings_and_string_values() {
    let owned = String::from("2 days");
    assert_eq!(ms(&owned).unwrap(), 172800000.0);
    let value: StringValue = "1h".parse().unwrap();
    assert_eq!(ms(&value), 3600000.0);
}

#[test]
fn ms_number_long() {
    let l = |n: f64| ms_with(n, LONG).unwrap();
    assert_eq!(l(500.0), "500 ms");
    assert_eq!(l(-500.0), "-500 ms");
    assert_eq!(l(1000.0), "1 second");
    assert_eq!(l(1200.0), "1 second");
    assert_eq!(l(10000.0), "10 seconds");
    assert_eq!(l(-1000.0), "-1 second");
    assert_eq!(l(-10000.0), "-10 seconds");
    assert_eq!(l(60.0 * 1000.0), "1 minute");
    assert_eq!(l(60.0 * 10000.0), "10 minutes");
    assert_eq!(l(60.0 * 60.0 * 1000.0), "1 hour");
    assert_eq!(l(60.0 * 60.0 * 10000.0), "10 hours");
    assert_eq!(l(1.0 * 24.0 * 60.0 * 60.0 * 1000.0), "1 day");
    assert_eq!(l(6.0 * 24.0 * 60.0 * 60.0 * 1000.0), "6 days");
    assert_eq!(l(-1.0 * 6.0 * 24.0 * 60.0 * 60.0 * 1000.0), "-6 days");
    assert_eq!(l(1.0 * 7.0 * 24.0 * 60.0 * 60.0 * 1000.0), "1 week");
    assert_eq!(l(2.0 * 7.0 * 24.0 * 60.0 * 60.0 * 1000.0), "2 weeks");
    assert_eq!(l(30.4375 * 24.0 * 60.0 * 60.0 * 1000.0), "1 month");
    assert_eq!(l(30.4375 * 24.0 * 60.0 * 60.0 * 10000.0), "10 months");
    assert_eq!(l(365.25 * 24.0 * 60.0 * 60.0 * 1000.0 + 1.0), "1 year");
    assert_eq!(l(365.25 * 24.0 * 60.0 * 60.0 * 10000.0 + 1.0), "10 years");
    assert_eq!(
        l(-1.0 * 365.25 * 24.0 * 60.0 * 60.0 * 10000.0 - 1.0),
        "-10 years"
    );
    assert_eq!(l(234234234.0), "3 days");
    assert_eq!(l(-234234234.0), "-3 days");
}

#[test]
fn ms_number_short() {
    assert_eq!(ms(500).unwrap(), "500ms");
    assert_eq!(ms(-500).unwrap(), "-500ms");
    assert_eq!(ms(1000).unwrap(), "1s");
    assert_eq!(ms(-10000).unwrap(), "-10s");
    assert_eq!(ms(60 * 1000).unwrap(), "1m");
    assert_eq!(ms(-60 * 10000).unwrap(), "-10m");
    assert_eq!(ms(60 * 60 * 1000).unwrap(), "1h");
    assert_eq!(ms(24 * 60 * 60 * 6000).unwrap(), "6d");
    assert_eq!(ms(2 * 7 * 24 * 60 * 60 * 1000).unwrap(), "2w");
    assert_eq!(ms(-2 * 7 * 24 * 60 * 60 * 1000).unwrap(), "-2w");
    assert_eq!(ms(30.4375 * 24.0 * 60.0 * 60.0 * 1200.0).unwrap(), "1mo");
    assert_eq!(
        ms(-1.0 * 30.4375 * 24.0 * 60.0 * 60.0 * 10000.0).unwrap(),
        "-10mo"
    );
    assert_eq!(
        ms(365.25 * 24.0 * 60.0 * 60.0 * 1200.0 + 1.0).unwrap(),
        "1y"
    );
    assert_eq!(
        ms(-1.0 * 365.25 * 24.0 * 60.0 * 60.0 * 1000.0 - 1.0).unwrap(),
        "-1y"
    );
    assert_eq!(ms(234234234_i64).unwrap(), "3d");
    assert_eq!(ms(-234234234_i64).unwrap(), "-3d");
}

#[test]
fn ms_round_trips() {
    assert_eq!(ms(ms("10 hours").unwrap()).unwrap(), "10h");
    assert_eq!(ms_with(ms("10 hours").unwrap(), LONG).unwrap(), "10 hours");
}

#[test]
fn ms_errors_on_non_finite_numbers() {
    for n in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(ms(n), Err(Error::NonFinite(_))));
    }
}

#[test]
fn durations() {
    assert_eq!(ms(Duration::from_secs(120)), "2m");
    assert_eq!(ms_with(Duration::from_secs(120), LONG), "2 minutes");
    assert_eq!(
        parse_duration("2.5 hrs").unwrap(),
        Duration::from_secs(9000)
    );
    assert_eq!(parse_duration("100").unwrap(), Duration::from_millis(100));
    assert!(matches!(parse_duration("-1h"), Err(Error::OutOfRange(_))));
    assert!(matches!(
        parse_duration("1e400"),
        Err(Error::InvalidFormat(_))
    ));
}
