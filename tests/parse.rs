//! Port of the original `src/parse.test.ts`.

use ms::{parse, Error};

#[test]
fn should_not_return_an_error() {
    assert!(parse("1m").is_ok());
}

#[test]
fn should_preserve_ms() {
    assert_eq!(parse("100").unwrap(), 100.0);
}

#[test]
fn should_convert_short_units() {
    assert_eq!(parse("1m").unwrap(), 60000.0);
    assert_eq!(parse("1h").unwrap(), 3600000.0);
    assert_eq!(parse("2d").unwrap(), 172800000.0);
    assert_eq!(parse("3w").unwrap(), 1814400000.0);
    assert_eq!(parse("1s").unwrap(), 1000.0);
    assert_eq!(parse("100ms").unwrap(), 100.0);
    assert_eq!(parse("1mo").unwrap(), 2629800000.0);
    assert_eq!(parse("1y").unwrap(), 31557600000.0);
}

#[test]
fn should_work_with_decimals() {
    assert_eq!(parse("1.5h").unwrap(), 5400000.0);
}

#[test]
fn should_work_with_multiple_spaces() {
    assert_eq!(parse("1   s").unwrap(), 1000.0);
}

#[test]
fn should_error_if_invalid() {
    // The JavaScript version returns NaN here; the Rust port returns an error.
    for s in [
        "☃", "10-.5", "foo", "ms", "1.", "1 . 5", "-", ".", "1x", "1 sss", " 1s", "1s ",
    ] {
        assert!(
            matches!(parse(s), Err(Error::InvalidFormat(_))),
            "{s:?} should be rejected"
        );
    }
}

#[test]
fn should_be_case_insensitive() {
    assert_eq!(parse("53 YeArS").unwrap(), 1672552800000.0);
    assert_eq!(parse("53 WeEkS").unwrap(), 32054400000.0);
    assert_eq!(parse("53 DaYS").unwrap(), 4579200000.0);
    assert_eq!(parse("53 HoUrs").unwrap(), 190800000.0);
    assert_eq!(parse("53 MiLliSeCondS").unwrap(), 53.0);
    assert_eq!(parse("1.5H").unwrap(), 5400000.0);
}

#[test]
fn should_work_with_numbers_starting_with_dot() {
    assert_eq!(parse(".5ms").unwrap(), 0.5);
}

#[test]
fn should_work_with_negative_numbers() {
    assert_eq!(parse("-100ms").unwrap(), -100.0);
    assert_eq!(parse("-1.5h").unwrap(), -5400000.0);
    assert_eq!(parse("-10.5h").unwrap(), -37800000.0);
    assert_eq!(parse("-.5h").unwrap(), -1800000.0);
}

#[test]
fn should_convert_long_units() {
    assert_eq!(parse("53 milliseconds").unwrap(), 53.0);
    assert_eq!(parse("17 msecs").unwrap(), 17.0);
    assert_eq!(parse("1 sec").unwrap(), 1000.0);
    assert_eq!(parse("1 min").unwrap(), 60000.0);
    assert_eq!(parse("1 hr").unwrap(), 3600000.0);
    assert_eq!(parse("2 days").unwrap(), 172800000.0);
    assert_eq!(parse("1 week").unwrap(), 604800000.0);
    assert_eq!(parse("1 month").unwrap(), 2629800000.0);
    assert_eq!(parse("1 year").unwrap(), 31557600000.0);
    assert_eq!(parse("1.5 hours").unwrap(), 5400000.0);
    assert_eq!(parse("-100 milliseconds").unwrap(), -100.0);
    assert_eq!(parse("-1.5 hours").unwrap(), -5400000.0);
    assert_eq!(parse("-.5 hr").unwrap(), -1800000.0);
}

#[test]
fn should_accept_every_unit_spelling() {
    let cases: [(&str, f64); 8] = [
        ("years year yrs yr y", ms::YEAR),
        ("months month mo", ms::MONTH),
        ("weeks week w", ms::WEEK),
        ("days day d", ms::DAY),
        ("hours hour hrs hr h", ms::HOUR),
        ("minutes minute mins min m", ms::MINUTE),
        ("seconds second secs sec s", ms::SECOND),
        ("milliseconds millisecond msecs msec ms", 1.0),
    ];
    for (units, size) in cases {
        for unit in units.split(' ') {
            for spelled in [unit.to_owned(), unit.to_uppercase(), capitalize(unit)] {
                assert_eq!(parse(&format!("2{spelled}")).unwrap(), 2.0 * size);
                assert_eq!(parse(&format!("2 {spelled}")).unwrap(), 2.0 * size);
            }
        }
    }
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    let first = chars.next().unwrap().to_ascii_uppercase();
    std::iter::once(first).chain(chars).collect()
}

#[test]
fn should_error_on_empty_string() {
    assert!(matches!(parse(""), Err(Error::InvalidLength(_))));
}

#[test]
fn should_error_on_strings_over_100_characters() {
    assert!(matches!(
        parse(&"▲".repeat(101)),
        Err(Error::InvalidLength(_))
    ));
    // Exactly 100 characters passes the length check (then fails to parse).
    assert!(matches!(
        parse(&"▲".repeat(100)),
        Err(Error::InvalidFormat(_))
    ));
    // Length is measured in UTF-16 code units, like JavaScript's `length`.
    assert!(matches!(
        parse(&"😀".repeat(51)),
        Err(Error::InvalidLength(_))
    ));
    let long_number = format!("{}ms", "1".repeat(98));
    assert!(parse(&long_number).is_ok());
}
