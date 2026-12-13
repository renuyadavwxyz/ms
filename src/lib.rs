//! Tiny millisecond conversion utility.
//!
//! A Rust port of [vercel/ms](https://github.com/vercel/ms). It converts
//! human-readable time strings into milliseconds and back again, with the same
//! results as the original JavaScript library.
//!
//! ```
//! use ms::{ms, ms_with, Options};
//!
//! assert_eq!(ms("2 days").unwrap(), 172_800_000.0);
//! assert_eq!(ms("1h").unwrap(), 3_600_000.0);
//! assert_eq!(ms("-.5 hr").unwrap(), -1_800_000.0);
//!
//! assert_eq!(ms(60_000).unwrap(), "1m");
//! assert_eq!(ms_with(2 * 60_000, Options { long: true }).unwrap(), "2 minutes");
//! ```
//!
//! The library has no dependencies and no `unsafe` code.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::fmt;
use std::str::FromStr;
use std::time::Duration;

/// Milliseconds in one second.
pub const SECOND: f64 = 1000.0;
/// Milliseconds in one minute.
pub const MINUTE: f64 = SECOND * 60.0;
/// Milliseconds in one hour.
pub const HOUR: f64 = MINUTE * 60.0;
/// Milliseconds in one day.
pub const DAY: f64 = HOUR * 24.0;
/// Milliseconds in one week.
pub const WEEK: f64 = DAY * 7.0;
/// Milliseconds in one (Julian) year of 365.25 days.
pub const YEAR: f64 = DAY * 365.25;
/// Milliseconds in one month, defined as a twelfth of [`YEAR`].
pub const MONTH: f64 = YEAR / 12.0;

/// Longest input, in UTF-16 code units, that [`parse`] accepts. Matches the
/// JavaScript library, which measures `string.length`.
pub const MAX_INPUT_LEN: usize = 100;

/// Options for formatting.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Options {
    /// Use verbose formatting (`"1 minute"` instead of `"1m"`).
    pub long: bool,
}

/// Errors returned by this crate.
#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// The input string is empty or longer than [`MAX_INPUT_LEN`].
    InvalidLength(String),
    /// The input string is not a number optionally followed by a known unit.
    ///
    /// The JavaScript library returns `NaN` in this case; this port returns
    /// an error instead.
    InvalidFormat(String),
    /// The number to format is `NaN` or infinite.
    NonFinite(f64),
    /// The value cannot be represented as a [`Duration`] (it is negative or
    /// too large).
    OutOfRange(f64),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InvalidLength(v) => write!(
                f,
                "value provided to ms::parse() must be a string with length between 1 and {MAX_INPUT_LEN}. value={v:?}"
            ),
            Error::InvalidFormat(v) => write!(
                f,
                "value provided to ms::parse() is not a valid duration. value={v:?}"
            ),
            Error::NonFinite(v) => write!(
                f,
                "value provided to ms::format() must be a finite number. value={v}"
            ),
            Error::OutOfRange(v) => {
                write!(f, "value cannot be represented as a Duration. value={v}")
            }
        }
    }
}

impl std::error::Error for Error {}

// ---------------------------------------------------------------------------
// Parsing
// ---------------------------------------------------------------------------

/// Parse the given string and return milliseconds.
///
/// Accepts a number (`-?\d*\.?\d+`), optional spaces, and an optional unit,
/// matched without regard to case. Without a unit the number is taken as
/// milliseconds.
///
/// | Unit         | Spellings                                                    |
/// |--------------|--------------------------------------------------------------|
/// | years        | `years`, `year`, `yrs`, `yr`, `y`                            |
/// | months       | `months`, `month`, `mo`                                      |
/// | weeks        | `weeks`, `week`, `w`                                         |
/// | days         | `days`, `day`, `d`                                           |
/// | hours        | `hours`, `hour`, `hrs`, `hr`, `h`                            |
/// | minutes      | `minutes`, `minute`, `mins`, `min`, `m`                      |
/// | seconds      | `seconds`, `second`, `secs`, `sec`, `s`                      |
/// | milliseconds | `milliseconds`, `millisecond`, `msecs`, `msec`, `ms`         |
///
/// # Errors
///
/// [`Error::InvalidLength`] if the string is empty or longer than
/// [`MAX_INPUT_LEN`]; [`Error::InvalidFormat`] if it cannot be parsed.
///
/// ```
/// assert_eq!(ms::parse("1.5h").unwrap(), 5_400_000.0);
/// assert_eq!(ms::parse("53 YeArS").unwrap(), 1_672_552_800_000.0);
/// assert!(ms::parse("foo").is_err());
/// ```
pub fn parse(s: &str) -> Result<f64, Error> {
    let len = s.encode_utf16().count();
    if len == 0 || len > MAX_INPUT_LEN {
        return Err(Error::InvalidLength(s.to_owned()));
    }
    parse_unchecked(s).ok_or_else(|| Error::InvalidFormat(s.to_owned()))
}

/// Parse a [`StringValue`], which is known to be valid, and return
/// milliseconds.
///
/// This is the Rust counterpart of the TypeScript `parseStrict`, which only
/// accepts strings whose shape is checked by the compiler. In Rust the check
/// happens once, when the [`StringValue`] is built, so this cannot fail.
///
/// ```
/// let v: ms::StringValue = "1h".parse().unwrap();
/// assert_eq!(ms::parse_strict(&v), 3_600_000.0);
/// ```
pub fn parse_strict(value: &StringValue) -> f64 {
    value.millis
}

/// Parse the given string into a [`Duration`].
///
/// # Errors
///
/// Everything [`parse`] rejects, plus [`Error::OutOfRange`] for negative or
/// overly large values.
///
/// ```
/// use std::time::Duration;
/// assert_eq!(ms::parse_duration("1.5s").unwrap(), Duration::from_millis(1500));
/// ```
pub fn parse_duration(s: &str) -> Result<Duration, Error> {
    let millis = parse(s)?;
    let secs = millis / SECOND;
    #[allow(clippy::cast_precision_loss)]
    if !(0.0..u64::MAX as f64).contains(&secs) {
        return Err(Error::OutOfRange(millis));
    }
    Ok(Duration::from_secs_f64(secs))
}

/// Hand-written equivalent of the JavaScript regular expression
/// `/^(-?\d*\.?\d+) *(<units>)?$/i`.
fn parse_unchecked(s: &str) -> Option<f64> {
    let bytes = s.as_bytes();
    let is_digit = |i: usize| bytes.get(i).is_some_and(u8::is_ascii_digit);

    let mut i = 0;
    if bytes.first() == Some(&b'-') {
        i += 1;
    }
    let int_start = i;
    while is_digit(i) {
        i += 1;
    }
    if bytes.get(i) == Some(&b'.') {
        let frac_start = i + 1;
        let mut j = frac_start;
        while is_digit(j) {
            j += 1;
        }
        if j == frac_start {
            return None; // `\.` must be followed by at least one digit
        }
        i = j;
    } else if i == int_start {
        return None; // no digits at all
    }
    let number = &s[..i];

    while bytes.get(i) == Some(&b' ') {
        i += 1;
    }
    let unit = &s[i..];

    let multiplier = unit_multiplier(unit)?;
    let n: f64 = number.parse().ok()?;
    Some(if multiplier == 1.0 { n } else { n * multiplier })
}

/// Milliseconds per unit, for a unit spelled in any ASCII case. An empty unit
/// means milliseconds.
fn unit_multiplier(unit: &str) -> Option<f64> {
    if unit.len() > "milliseconds".len() || !unit.is_ascii() {
        return None;
    }
    Some(match unit.to_ascii_lowercase().as_str() {
        "years" | "year" | "yrs" | "yr" | "y" => YEAR,
        "months" | "month" | "mo" => MONTH,
        "weeks" | "week" | "w" => WEEK,
        "days" | "day" | "d" => DAY,
        "hours" | "hour" | "hrs" | "hr" | "h" => HOUR,
        "minutes" | "minute" | "mins" | "min" | "m" => MINUTE,
        "seconds" | "second" | "secs" | "sec" | "s" => SECOND,
        "" | "milliseconds" | "millisecond" | "msecs" | "msec" | "ms" => 1.0,
        _ => return None,
    })
}

/// A string known to be a valid `ms` value, such as `"1h"` or `"2.5 days"`.
///
/// Build one with [`str::parse`] or [`TryFrom`]; it caches the parsed value.
#[derive(Debug, Clone, PartialEq)]
pub struct StringValue {
    text: String,
    millis: f64,
}

impl StringValue {
    /// The original text.
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// The value in milliseconds.
    pub fn millis(&self) -> f64 {
        self.millis
    }
}

impl FromStr for StringValue {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(StringValue {
            millis: parse(s)?,
            text: s.to_owned(),
        })
    }
}

impl TryFrom<&str> for StringValue {
    type Error = Error;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        s.parse()
    }
}

impl TryFrom<String> for StringValue {
    type Error = Error;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        let millis = parse(&s)?;
        Ok(StringValue { text: s, millis })
    }
}

impl AsRef<str> for StringValue {
    fn as_ref(&self) -> &str {
        &self.text
    }
}

impl fmt::Display for StringValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

// ---------------------------------------------------------------------------
// Formatting
// ---------------------------------------------------------------------------

/// Format milliseconds in the short style, such as `"1m"` or `"-3d"`.
///
/// # Errors
///
/// [`Error::NonFinite`] if `ms` is `NaN` or infinite.
///
/// ```
/// assert_eq!(ms::format(2000.0).unwrap(), "2s");
/// assert_eq!(ms::format(234_234_234.0).unwrap(), "3d");
/// ```
pub fn format(ms: f64) -> Result<String, Error> {
    format_with(ms, Options::default())
}

/// Format milliseconds in the long style, such as `"1 minute"` or
/// `"-3 days"`.
///
/// # Errors
///
/// [`Error::NonFinite`] if `ms` is `NaN` or infinite.
///
/// ```
/// assert_eq!(ms::format_long(10_000.0).unwrap(), "10 seconds");
/// ```
pub fn format_long(ms: f64) -> Result<String, Error> {
    format_with(ms, Options { long: true })
}

/// Format milliseconds with the given [`Options`].
///
/// # Errors
///
/// [`Error::NonFinite`] if `ms` is `NaN` or infinite.
pub fn format_with(ms: f64, options: Options) -> Result<String, Error> {
    if !ms.is_finite() {
        return Err(Error::NonFinite(ms));
    }
    Ok(if options.long {
        fmt_long(ms)
    } else {
        fmt_short(ms)
    })
}

/// Format a [`Duration`].
///
/// ```
/// use std::time::Duration;
/// assert_eq!(ms::format_duration(Duration::from_secs(90), false), "2m");
/// assert_eq!(ms::format_duration(Duration::from_secs(90), true), "2 minutes");
/// ```
pub fn format_duration(duration: Duration, long: bool) -> String {
    let millis = duration.as_secs_f64() * SECOND;
    if long {
        fmt_long(millis)
    } else {
        fmt_short(millis)
    }
}

const SHORT_UNITS: [(f64, &str); 7] = [
    (YEAR, "y"),
    (MONTH, "mo"),
    (WEEK, "w"),
    (DAY, "d"),
    (HOUR, "h"),
    (MINUTE, "m"),
    (SECOND, "s"),
];

const LONG_UNITS: [(f64, &str); 7] = [
    (YEAR, "year"),
    (MONTH, "month"),
    (WEEK, "week"),
    (DAY, "day"),
    (HOUR, "hour"),
    (MINUTE, "minute"),
    (SECOND, "second"),
];

fn fmt_short(ms: f64) -> String {
    let ms_abs = ms.abs();
    for (size, suffix) in SHORT_UNITS {
        if ms_abs >= size {
            return format!("{}{suffix}", js_number(js_round(ms / size)));
        }
    }
    format!("{}ms", js_number(ms))
}

fn fmt_long(ms: f64) -> String {
    let ms_abs = ms.abs();
    for (size, name) in LONG_UNITS {
        if ms_abs >= size {
            let plural = if ms_abs >= size * 1.5 { "s" } else { "" };
            return format!("{} {name}{plural}", js_number(js_round(ms / size)));
        }
    }
    format!("{} ms", js_number(ms))
}

/// JavaScript's `Math.round`: halves round towards positive infinity, so
/// `-2.5` becomes `-2` (Rust's `f64::round` would give `-3`).
fn js_round(x: f64) -> f64 {
    let floor = x.floor();
    if x - floor >= 0.5 {
        floor + 1.0
    } else {
        floor
    }
}

/// JavaScript's `Number.prototype.toString()` for finite numbers: the
/// shortest round-trip digits, in plain notation for exponents from -7 to 20
/// and exponential notation outside that range.
fn js_number(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    if x == 0.0 {
        return "0".into(); // also covers -0
    }

    // `{:e}` gives the shortest round-trip digits, e.g. "1.2345e3".
    let sci = format!("{:e}", x.abs());
    let (mantissa, exp) = sci.split_once('e').expect("LowerExp output has an 'e'");
    let digits: String = mantissa.chars().filter(|&c| c != '.').collect();
    let k = digits.len() as i32;
    let n = exp.parse::<i32>().expect("LowerExp exponent is an integer") + 1;

    let body = if k <= n && n <= 21 {
        format!("{digits}{}", "0".repeat((n - k) as usize))
    } else if 0 < n && n <= 21 {
        let (int, frac) = digits.split_at(n as usize);
        format!("{int}.{frac}")
    } else if -6 < n && n <= 0 {
        format!("0.{}{digits}", "0".repeat((-n) as usize))
    } else {
        let e = n - 1;
        let sign = if e < 0 { '-' } else { '+' };
        let (first, rest) = digits.split_at(1);
        if rest.is_empty() {
            format!("{first}e{sign}{}", e.abs())
        } else {
            format!("{first}.{rest}e{sign}{}", e.abs())
        }
    };

    if x < 0.0 {
        format!("-{body}")
    } else {
        body
    }
}

// ---------------------------------------------------------------------------
// The `ms` entry point
// ---------------------------------------------------------------------------

/// Values accepted by [`ms`]: strings are parsed to milliseconds, numbers are
/// formatted to strings.
pub trait MsValue {
    /// What [`ms`] returns for this input.
    type Output;

    /// Convert with the given options. Options only affect formatting.
    fn convert(self, options: Options) -> Self::Output;
}

impl MsValue for &str {
    type Output = Result<f64, Error>;

    fn convert(self, _options: Options) -> Self::Output {
        parse(self)
    }
}

impl MsValue for &String {
    type Output = Result<f64, Error>;

    fn convert(self, _options: Options) -> Self::Output {
        parse(self)
    }
}

impl MsValue for &StringValue {
    type Output = f64;

    fn convert(self, _options: Options) -> Self::Output {
        parse_strict(self)
    }
}

impl MsValue for Duration {
    type Output = String;

    fn convert(self, options: Options) -> Self::Output {
        format_duration(self, options.long)
    }
}

// Exactly one integer type and one float type are implemented, so that bare
// literals such as `ms(60_000)` and `ms(1.5)` infer without annotations. Cast
// other number types with `as i64` or `as f64`.

impl MsValue for f64 {
    type Output = Result<String, Error>;

    fn convert(self, options: Options) -> Self::Output {
        format_with(self, options)
    }
}

impl MsValue for i64 {
    type Output = Result<String, Error>;

    #[allow(clippy::cast_precision_loss)]
    fn convert(self, options: Options) -> Self::Output {
        format_with(self as f64, options)
    }
}

/// Parse a string to milliseconds, or format a number of milliseconds as a
/// string.
///
/// ```
/// use ms::ms;
///
/// assert_eq!(ms("10h").unwrap(), 36_000_000.0);
/// assert_eq!(ms(-3 * 60_000).unwrap(), "-3m");
/// assert_eq!(ms(ms("10 hours").unwrap()).unwrap(), "10h");
/// ```
pub fn ms<T: MsValue>(value: T) -> T::Output {
    value.convert(Options::default())
}

/// Like [`ms`], with [`Options`].
///
/// ```
/// use ms::{ms_with, Options};
///
/// assert_eq!(ms_with(60_000, Options { long: true }).unwrap(), "1 minute");
/// ```
pub fn ms_with<T: MsValue>(value: T, options: Options) -> T::Output {
    value.convert(options)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn js_round_matches_javascript() {
        assert_eq!(js_round(2.5), 3.0);
        assert_eq!(js_round(-2.5), -2.0);
        assert_eq!(js_round(-2.6), -3.0);
        assert_eq!(js_round(0.49999999999999994), 0.0);
        assert_eq!(js_round(1e300), 1e300);
    }

    #[test]
    fn js_number_matches_javascript() {
        assert_eq!(js_number(500.0), "500");
        assert_eq!(js_number(-0.0), "0");
        assert_eq!(js_number(0.5), "0.5");
        assert_eq!(js_number(-1.25), "-1.25");
        assert_eq!(js_number(123.456), "123.456");
        assert_eq!(js_number(0.000001), "0.000001");
        assert_eq!(js_number(1e-7), "1e-7");
        assert_eq!(js_number(1.5e-10), "1.5e-10");
        assert_eq!(js_number(1e20), "100000000000000000000");
        assert_eq!(js_number(1e21), "1e+21");
        assert_eq!(js_number(-1.2345e25), "-1.2345e+25");
        assert_eq!(js_number(0.1 + 0.2), "0.30000000000000004");
    }

    #[test]
    fn unit_multiplier_rejects_unknown_units() {
        assert_eq!(unit_multiplier("ms"), Some(1.0));
        assert_eq!(unit_multiplier("MS"), Some(1.0));
        assert_eq!(unit_multiplier("x"), None);
        assert_eq!(unit_multiplier("ſ"), None); // long s does not fold to "s"
    }
}
