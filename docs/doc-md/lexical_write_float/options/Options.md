**lexical_write_float > options > Options**

# Module: options::Options

## Contents

**Functions**

- [`buffer_size_const`](#buffer_size_const) - Get an upper bound on the required buffer size.
- [`decimal_point`](#decimal_point) - Get the character to separate the integer from the fraction components.
- [`exponent`](#exponent) - Get the character to designate the exponent component of a float.
- [`inf_string`](#inf_string) - Get the string representation for `Infinity`.
- [`is_valid`](#is_valid) - Check if the options state is valid.
- [`max_significant_digits`](#max_significant_digits) - Get the maximum number of significant digits to write.
- [`min_significant_digits`](#min_significant_digits) - Get the minimum number of significant digits to write.
- [`nan_string`](#nan_string) - Get the string representation for `NaN`.
- [`positive_exponent_break`](#positive_exponent_break) - Get the maximum exponent prior to using scientific notation.
- [`round_mode`](#round_mode) - Get the rounding mode for writing digits with precision control.
- [`trim_floats`](#trim_floats) - Get if we should trim a trailing `".0"` from integral floats.

---

## lexical_write_float::options::Options::buffer_size_const

*Function*

Get an upper bound on the required buffer size.

This is used when custom formatting options, such as significant
digits specifiers or custom exponent breaks, are used, which
can lead to more or less significant digits being written than
expected. If using the default formatting options, then this will
always be [`FORMATTED_SIZE`][FormattedSize::FORMATTED_SIZE] or
[`FORMATTED_SIZE_DECIMAL`][FormattedSize::FORMATTED_SIZE_DECIMAL],
depending on the radix.

# Examples

```rust
# #[cfg(all(feature = "format", feature = "radix"))] {
use core::{num, str};

use lexical_write_float::{FormattedSize, Options, ToLexicalWithOptions};
use lexical_write_float::format::STANDARD;

const DEFAULT: Options = Options::builder()
    // require at least 3 significant digits, so `0.01` would be `"0.0100"`.
    .min_significant_digits(num::NonZeroUsize::new(3))
    // allow at most 5 significant digits, so `1.23456` would be `"1.2346"`.
    .max_significant_digits(num::NonZeroUsize::new(5))
    // build our format, erroring if it's invalid
    .build_strict();
assert_eq!(DEFAULT.buffer_size_const::<f64, STANDARD>(), f64::FORMATTED_SIZE_DECIMAL);

const CUSTOM: Options = Options::builder()
    // require at least 300 significant digits.
    .min_significant_digits(num::NonZeroUsize::new(300))
    // allow at most 500 significant digits.
    .max_significant_digits(num::NonZeroUsize::new(500))
    // only write values with magnitude above 1e300 in exponent notation
    .positive_exponent_break(num::NonZeroI32::new(300))
    // only write values with magnitude below 1e-300 in exponent notation
    .negative_exponent_break(num::NonZeroI32::new(-300))
    .build_strict();
// 300 for the significant digits (500 is never reachable), 300 extra
// due to the exponent breakoff, 1 for the sign, 1 for the decimal point
// in all cases, this is enough including the exponent character and sign.
assert_eq!(CUSTOM.buffer_size_const::<f64, STANDARD>(), 602);

// now, write out value to bytes
const SIZE: usize = CUSTOM.buffer_size_const::<f64, STANDARD>();
let mut buffer = [0u8; SIZE];
let value = 1.23456e-299f64;
let digits = value.to_lexical_with_options::<STANDARD>(&mut buffer, &CUSTOM);

// validate our printed digits. 600!
assert_eq!(digits.len(), 600);
assert!(!digits.contains(&b'e') && !digits.contains(&b'E'));
assert!(digits.starts_with(b"0.000000000000000000000000"));

// validate the round-trip
assert_eq!(str::from_utf8(digits).unwrap().parse::<f64>(), Ok(value));

// let's serialize a slightly smaller value
let value = 1.23456e-301f64;
let digits = value.to_lexical_with_options::<STANDARD>(&mut buffer, &CUSTOM);
assert_eq!(digits.len(), 306);
let digits = value.to_lexical_with_options::<STANDARD>(&mut buffer, &CUSTOM);
# }
```

```rust
fn buffer_size_const<T, const FORMAT>(self: &Self) -> usize
```



## lexical_write_float::options::Options::decimal_point

*Function*

Get the character to separate the integer from the fraction components.

Any non-control character is valid, but `\t` to `\r` are also valid.
The full range is `[0x09, 0x0D]` and `[0x20, 0x7F]`. Defaults to `.`.

# Examples

```rust
use lexical_write_float::Options;

const OPTIONS: Options = Options::builder()
    .exponent(b',')
    .build_strict();
assert_eq!(OPTIONS.exponent(), b',');
```

```rust
fn decimal_point(self: &Self) -> u8
```



## lexical_write_float::options::Options::exponent

*Function*

Get the character to designate the exponent component of a float.

Any non-control character is valid, but `\t` to `\r` are also valid.
The full range is `[0x09, 0x0D]` and `[0x20, 0x7F]`. Defaults to `e`.

# Examples

```rust
use lexical_write_float::Options;

const OPTIONS: Options = Options::builder()
    .exponent(b'^')
    .build_strict();
assert_eq!(OPTIONS.exponent(), b'^');
```

```rust
fn exponent(self: &Self) -> u8
```



## lexical_write_float::options::Options::inf_string

*Function*

Get the string representation for `Infinity`.

The first character must start with `I` or `i` and all characters must
be valid ASCII letters (`A-Z` or `a-z`). If set to `None`, then writing
[`Infinity`][f64::INFINITY] returns an error. Defaults to `inf`.

# Examples

```rust
use lexical_write_float::Options;

const OPTIONS: Options = Options::builder()
    .inf_string(Some(b"infinity"))
    .build_strict();
assert_eq!(OPTIONS.inf_string(), Some(b"infinity".as_ref()));
```

```rust
fn inf_string(self: &Self) -> Option<&'static [u8]>
```



## lexical_write_float::options::Options::is_valid

*Function*

Check if the options state is valid.

```rust
fn is_valid(self: &Self) -> bool
```



## lexical_write_float::options::Options::max_significant_digits

*Function*

Get the maximum number of significant digits to write.

This limits the total number of written digits, truncating based
on the [`round_mode`] if more digits would normally be written. If
no value is provided, then it writes as many digits as required to
create an unambiguous representation of the float.

# Examples

```rust
use core::num::NonZeroUsize;

use lexical_write_float::Options;

const MAX_DIGITS: Option<NonZeroUsize> = NonZeroUsize::new(300);
const OPTIONS: Options = Options::builder()
    .max_significant_digits(MAX_DIGITS)
    .build_strict();
assert_eq!(OPTIONS.max_significant_digits(), MAX_DIGITS);
```

[`round_mode`]: Self::round_mode

```rust
fn max_significant_digits(self: &Self) -> OptionUsize
```



## lexical_write_float::options::Options::min_significant_digits

*Function*

Get the minimum number of significant digits to write.

If more digits exist, such as writing "1.2" with a minimum of 5
significant digits, then `0`s are appended to the end of the digits.
If no value is provided, then it writes as few digits as required to
create an unambiguous representation of the float.

# Examples

```rust
use core::num::NonZeroUsize;

use lexical_write_float::Options;

const MIN_DIGITS: Option<NonZeroUsize> = NonZeroUsize::new(10);
const OPTIONS: Options = Options::builder()
    .min_significant_digits(MIN_DIGITS)
    .build_strict();
assert_eq!(OPTIONS.min_significant_digits(), MIN_DIGITS);
```

```rust
fn min_significant_digits(self: &Self) -> OptionUsize
```



## lexical_write_float::options::Options::nan_string

*Function*

Get the string representation for `NaN`.

The first character must start with `N` or `n` and all characters must
be valid ASCII letters (`A-Z` or `a-z`). If set to `None`, then writing
[`NaN`][f64::NAN] returns an error. Defaults to `NaN`.

# Examples

```rust
use lexical_write_float::Options;

const OPTIONS: Options = Options::builder()
    .nan_string(Some(b"nan"))
    .build_strict();
assert_eq!(OPTIONS.nan_string(), Some(b"nan".as_ref()));
```

```rust
fn nan_string(self: &Self) -> Option<&'static [u8]>
```



## lexical_write_float::options::Options::positive_exponent_break

*Function*

Get the maximum exponent prior to using scientific notation.

If the value is set to `300`, then any value with magnitude `>= 1e300`
(for base 10) will be writen in exponent notation, while any lower
value will be written in decimal form. If no value is provided, for
decimal floats, this defaults to `9`.

# Examples

```rust
use core::num::NonZeroI32;

use lexical_write_float::Options;

const POS_BREAK: Option<NonZeroI32> = NonZeroI32::new(3);
const OPTIONS: Options = Options::builder()
    .positive_exponent_break(POS_BREAK)
    .build_strict();
assert_eq!(OPTIONS.positive_exponent_break(), POS_BREAK);
```

```rust
fn positive_exponent_break(self: &Self) -> OptionI32
```



## lexical_write_float::options::Options::round_mode

*Function*

Get the rounding mode for writing digits with precision control.

For example, writing `1.23456` with 5 significant digits with
[`RoundMode::Round`] would produce `"1.2346"` while
[`RoundMode::Truncate`] would produce `"1.2345"`. Defaults to
[`RoundMode::Round`].

# Examples

```rust
use lexical_write_float::{Options, RoundMode};

const OPTIONS: Options = Options::builder()
    .round_mode(RoundMode::Truncate)
    .build_strict();
assert_eq!(OPTIONS.round_mode(), RoundMode::Truncate);
```

```rust
fn round_mode(self: &Self) -> RoundMode
```



## lexical_write_float::options::Options::trim_floats

*Function*

Get if we should trim a trailing `".0"` from integral floats.

If used in conjunction with [`min_significant_digits`],
this will still trim all the significant digits if an integral
value is provided. Defaults to [`false`].

# Examples

```rust
use lexical_write_float::Options;

const OPTIONS: Options = Options::builder()
    .trim_floats(true)
    .build_strict();
assert_eq!(OPTIONS.trim_floats(), true);
```

[`min_significant_digits`]: Self::min_significant_digits

```rust
fn trim_floats(self: &Self) -> bool
```



