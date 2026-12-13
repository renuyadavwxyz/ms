//! Port of the original `src/parse-strict.test.ts`.
//!
//! In TypeScript, `parseStrict` relies on template literal types to reject
//! bad strings at compile time. In Rust the check happens when a
//! `StringValue` is built, after which `parse_strict` cannot fail.

use ms::{parse_strict, Error, StringValue};

fn strict(s: &str) -> f64 {
    let value: StringValue = s.parse().unwrap_or_else(|e| panic!("{s:?}: {e}"));
    parse_strict(&value)
}

#[test]
fn should_convert_values() {
    let cases: &[(&str, f64)] = &[
        ("100", 100.0),
        ("1m", 60000.0),
        ("1h", 3600000.0),
        ("2d", 172800000.0),
        ("3w", 1814400000.0),
        ("1s", 1000.0),
        ("100ms", 100.0),
        ("1mo", 2629800000.0),
        ("1y", 31557600000.0),
        ("1.5h", 5400000.0),
        ("1   s", 1000.0),
        ("53 YeArS", 1672552800000.0),
        ("53 WeEkS", 32054400000.0),
        ("53 DaYS", 4579200000.0),
        ("53 HoUrs", 190800000.0),
        ("53 MiLliSeCondS", 53.0),
        (".5ms", 0.5),
        ("-100ms", -100.0),
        ("-1.5h", -5400000.0),
        ("-10.5h", -37800000.0),
        ("-.5h", -1800000.0),
        ("53 milliseconds", 53.0),
        ("17 msecs", 17.0),
        ("1 sec", 1000.0),
        ("1 min", 60000.0),
        ("1 hr", 3600000.0),
        ("2 days", 172800000.0),
        ("1 week", 604800000.0),
        ("1 month", 2629800000.0),
        ("1 year", 31557600000.0),
        ("1.5 hours", 5400000.0),
        ("-100 milliseconds", -100.0),
        ("-1.5 hours", -5400000.0),
        ("-.5 hr", -1800000.0),
    ];
    for &(input, expected) in cases {
        assert_eq!(strict(input), expected, "{input:?}");
    }
}

#[test]
fn should_reject_invalid_values() {
    for s in ["☃", "10-.5", "foo"] {
        assert!(matches!(
            s.parse::<StringValue>(),
            Err(Error::InvalidFormat(_))
        ));
    }
    assert!(matches!(
        StringValue::try_from(""),
        Err(Error::InvalidLength(_))
    ));
    assert!(matches!(
        StringValue::try_from("▲".repeat(101)),
        Err(Error::InvalidLength(_))
    ));
}

#[test]
fn should_keep_the_original_text() {
    let v = StringValue::try_from("2 Days").unwrap();
    assert_eq!(v.as_str(), "2 Days");
    assert_eq!(v.to_string(), "2 Days");
    assert_eq!(v.millis(), 172800000.0);
}
