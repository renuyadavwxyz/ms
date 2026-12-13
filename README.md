<p align="center">
  <img alt="ms" src="./assets/ms-banner.svg" width="100%">
  <h1 align="center">ms (Rust)</h1>
</p>

A Rust port of [vercel/ms](https://github.com/vercel/ms), the tiny millisecond
conversion utility. It turns time strings like `"2 days"` into milliseconds
and milliseconds back into strings like `"2d"` or `"2 days"`, with the same
results as the JavaScript library. No dependencies, no `unsafe`.

## Examples

```rust
use ms::ms;

ms("2 days")   // Ok(172800000.0)
ms("1d")       // Ok(86400000.0)
ms("10h")      // Ok(36000000.0)
ms("2.5 hrs")  // Ok(9000000.0)
ms("2h")       // Ok(7200000.0)
ms("1m")       // Ok(60000.0)
ms("5s")       // Ok(5000.0)
ms("1y")       // Ok(31557600000.0)
ms("100")      // Ok(100.0)
ms("-3 days")  // Ok(-259200000.0)
ms("-1h")      // Ok(-3600000.0)
ms("-200")     // Ok(-200.0)
```

### Convert from milliseconds

```rust
use ms::ms;

ms(60000)                    // Ok("1m")
ms(2 * 60000)                // Ok("2m")
ms(-3 * 60000)               // Ok("-3m")
ms(ms("10 hours")?)          // Ok("10h")
```

### Time format written out

```rust
use ms::{ms_with, Options};

let long = Options { long: true };
ms_with(60000, long)             // Ok("1 minute")
ms_with(2 * 60000, long)         // Ok("2 minutes")
ms_with(-3 * 60000, long)        // Ok("-3 minutes")
ms_with(ms("10 hours")?, long)   // Ok("10 hours")
```

### Input formats (units)

| Unit         | Spellings                                            |
|--------------|------------------------------------------------------|
| years        | `years`, `year`, `yrs`, `yr`, `y`                    |
| months       | `months`, `month`, `mo`                              |
| weeks        | `weeks`, `week`, `w`                                 |
| days         | `days`, `day`, `d`                                   |
| hours        | `hours`, `hour`, `hrs`, `hr`, `h`                    |
| minutes      | `minutes`, `minute`, `mins`, `min`, `m`              |
| seconds      | `seconds`, `second`, `secs`, `sec`, `s`              |
| milliseconds | `milliseconds`, `millisecond`, `msecs`, `msec`, `ms` |

Units can be lowercase (`minutes`), uppercase (`MINUTES`) or capitalized
(`Minutes`), with or without spaces (`2 minutes`, `2minutes`). Without a unit
(`2`) the value is milliseconds. Fractional values like `0.5m`, `-0.5m`, `.5m`
and `-.5m` are supported. A year is 365.25 days and a month is a twelfth of a
year.

## Installation

Add it from this repository:

```toml
[dependencies]
ms = { git = "https://github.com/renuyadavwxyz/ms", branch = "rust-port" }
```

## API

| Rust                                    | JavaScript                  | Returns                     |
|-----------------------------------------|-----------------------------|-----------------------------|
| `ms(value)` / `ms_with(value, options)` | `ms(value, options)`        | parse for strings, format for numbers |
| `parse(&str)`                           | `parse(str)`                | `Result<f64, Error>`        |
| `parse_strict(&StringValue)`            | `parseStrict(value)`        | `f64`                       |
| `format(f64)` / `format_long(f64)`      | `format(ms, { long })`      | `Result<String, Error>`     |
| `format_with(f64, Options)`             | `format(ms, options)`       | `Result<String, Error>`     |
| `parse_duration(&str)`                  | (new)                       | `Result<Duration, Error>`   |
| `format_duration(Duration, bool)`       | (new)                       | `String`                    |

`ms()` accepts `&str`, `&String`, `&StringValue`, `Duration`, `i64` and
`f64`. Bare literals such as `ms(60000)` and `ms(1.5)` need no annotations;
cast other number types with `as i64` or `as f64`.

### Type safety

The TypeScript version uses template literal types so that `parseStrict` only
accepts strings the compiler knows are valid. Rust has no equivalent type, so
this port uses a checked wrapper instead: build a `StringValue` once, and
`parse_strict` can then never fail.

```rust
use ms::{parse_strict, StringValue};

fn timeout(value: &StringValue) -> f64 {
    parse_strict(value) // no Result: the value was checked when it was built
}

let one_hour: StringValue = "1h".parse()?; // Err if the string is invalid
timeout(&one_hour); // 3600000.0
```

### Differences from the JavaScript version

- **Invalid strings are errors.** Where JavaScript returns `NaN` for strings
  it can't parse, `parse` returns `Err(Error::InvalidFormat)`.
- **Wrong types can't happen.** JavaScript throws for `undefined`, `null`,
  arrays and objects; in Rust those calls do not compile.
- **Output matches exactly.** Formatting copies JavaScript's rounding
  (`Math.round(-2.5)` is `-2`) and number printing (`0.5`, `1e-7`, `1e+21`),
  so the strings are the same as the original library's.

## Command line

The crate also builds an `ms` binary:

```console
$ cargo run --quiet -- "2 days" 1h 90000
172800000
3600000
2m
$ cargo run --quiet -- --long 90000
2 minutes
```

Plain numbers are formatted; anything else is parsed.

## Development

```bash
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

The tests in `tests/` are ports of the original Jest suites
(`parse.test.ts`, `parse-strict.test.ts`, `format.test.ts`, `index.test.ts`),
with the same inputs and expected outputs.

## Credits

Original library by [Vercel](https://github.com/vercel/ms), MIT licensed. This
port keeps the same license.
