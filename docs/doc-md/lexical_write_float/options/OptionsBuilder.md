**lexical_write_float > options > OptionsBuilder**

# Module: options::OptionsBuilder

## Contents

**Functions**

- [`build_strict`](#build_strict) - Build the [`Options`] struct, panicking if the builder is invalid.
- [`get_inf_string`](#get_inf_string) - Get the string representation for `Infinity`.
- [`inf_string`](#inf_string) - Set the string representation for `Infinity`.
- [`is_valid`](#is_valid) - Check if the builder state is valid.
- [`max_significant_digits`](#max_significant_digits) - Set the maximum number of significant digits to write.
- [`min_significant_digits`](#min_significant_digits) - Set the minimum number of significant digits to write.
- [`nan_string`](#nan_string) - Set the string representation for `NaN`.
- [`round_mode`](#round_mode) - Set the rounding mode for writing digits with precision control.

---

## lexical_write_float::options::OptionsBuilder::build_strict

*Function*

Build the [`Options`] struct, panicking if the builder is invalid.

# Panics

If the built options are not valid. This should always
be used within a const context to avoid panics at runtime.

```rust
fn build_strict(self: &Self) -> Options
```



## lexical_write_float::options::OptionsBuilder::get_inf_string

*Function*

Get the string representation for `Infinity`.

The first character must start with `I` or `i` and all characters must
be valid ASCII letters (`A-Z` or `a-z`). If set to `None`, then writing
[`Infinity`][f64::INFINITY] returns an error. Defaults to `inf`.

# Examples

```rust
use lexical_write_float::Options;

let builder = Options::builder();
assert_eq!(builder.get_inf_string(), Some("inf".as_bytes()));
```

```rust
fn get_inf_string(self: &Self) -> Option<&'static [u8]>
```



## lexical_write_float::options::OptionsBuilder::inf_string

*Function*

Set the string representation for `Infinity`.

The first character must start with `I` or `i` and all characters must
be valid ASCII letters (`A-Z` or `a-z`). If set to `None`, then writing
[`Infinity`][f64::INFINITY] returns an error. Defaults to `inf`.

# Examples

```rust
use lexical_write_float::Options;

let builder = Options::builder()
    .inf_string(Some(b"infinity"));
assert_eq!(builder.get_inf_string(), Some(b"infinity".as_ref()));
```

Panics

Setting a value with more than 50 elements will panic at runtime. You
should always build the format using [`build_strict`] or checking
[`is_valid`] prior to using the format, to avoid unexpected panics.

[`FORMATTED_SIZE`]: `lexical_util::constants::FormattedSize::FORMATTED_SIZE`
[`build_strict`]: Self::build_strict
[`is_valid`]: Self::is_valid

```rust
fn inf_string(self: Self, inf_string: Option<&'static [u8]>) -> Self
```



## lexical_write_float::options::OptionsBuilder::is_valid

*Function*

Check if the builder state is valid.

```rust
fn is_valid(self: &Self) -> bool
```



## lexical_write_float::options::OptionsBuilder::max_significant_digits

*Function*

Set the maximum number of significant digits to write.

This limits the total number of written digits, truncating based
on the [`round_mode`] if more digits would normally be written. If
no value is provided, then it writes as many digits as required to
create an unambiguous representation of the float.

# Examples

```rust
use core::num::NonZeroUsize;

use lexical_write_float::Options;

let max_digits = NonZeroUsize::new(300);
let builder = Options::builder()
    .max_significant_digits(max_digits);
assert_eq!(builder.get_max_significant_digits(), max_digits);
```

# Panics

This will panic when building the options or writing the float if the
value is smaller than [`min_significant_digits`].

[`round_mode`]: Self::round_mode
[`min_significant_digits`]: Self::min_significant_digits

```rust
fn max_significant_digits(self: Self, max_significant_digits: OptionUsize) -> Self
```



## lexical_write_float::options::OptionsBuilder::min_significant_digits

*Function*

Set the minimum number of significant digits to write.

If more digits exist, such as writing "1.2" with a minimum of 5
significant digits, then `0`s are appended to the end of the digits.
If no value is provided, then it writes as few digits as required to
create an unambiguous representation of the float.

# Examples

```rust
use core::num::NonZeroUsize;

use lexical_write_float::Options;

let min_digits = NonZeroUsize::new(10);
let builder = Options::builder()
    .min_significant_digits(min_digits);
assert_eq!(builder.get_min_significant_digits(), min_digits);
```

# Panics

This will panic when building the options or writing the float if the
value is larger than [`max_significant_digits`].

[`max_significant_digits`]: Self::max_significant_digits

```rust
fn min_significant_digits(self: Self, min_significant_digits: OptionUsize) -> Self
```



## lexical_write_float::options::OptionsBuilder::nan_string

*Function*

Set the string representation for `NaN`.

The first character must start with `N` or `n` and all characters must
be valid ASCII letters (`A-Z` or `a-z`). If set to `None`, then writing
[`NaN`][f64::NAN] returns an error. Defaults to `NaN`.

# Examples

```rust
use lexical_write_float::Options;

let builder = Options::builder()
    .nan_string(Some(b"nan"));
assert_eq!(builder.get_nan_string(), Some(b"nan".as_ref()));
```

Panics

Setting a value with more than 50 elements will panic at runtime. You
should always build the format using [`build_strict`] or checking
[`is_valid`] prior to using the format, to avoid unexpected panics.

[`FORMATTED_SIZE`]: `lexical_util::constants::FormattedSize::FORMATTED_SIZE`
[`build_strict`]: Self::build_strict
[`is_valid`]: Self::is_valid

```rust
fn nan_string(self: Self, nan_string: Option<&'static [u8]>) -> Self
```



## lexical_write_float::options::OptionsBuilder::round_mode

*Function*

Set the rounding mode for writing digits with precision control.

For example, writing `1.23456` with 5 significant digits with
[`RoundMode::Round`] would produce `"1.2346"` while
[`RoundMode::Truncate`] would produce `"1.2345"`. Defaults to
[`RoundMode::Round`].

# Examples

```rust
# #[cfg(all(feature = "format", feature = "radix"))] {
use core::{num, str};

use lexical_write_float::{RoundMode, Options, ToLexicalWithOptions};
use lexical_write_float::format::STANDARD;

 let value = 1.23456f64;

// truncating
const TRUNCATE: Options = Options::builder()
    // truncate numbers when writing less digits than present, rather than round
    .round_mode(RoundMode::Truncate)
    // the maximum number of significant digits to write
    .max_significant_digits(num::NonZeroUsize::new(5))
    // build the options, panicking if they're invalid
    .build_strict();
const TRUNCATE_SIZE: usize = TRUNCATE.buffer_size_const::<f64, STANDARD>();
let mut buffer = [0u8; TRUNCATE_SIZE];
let digits = value.to_lexical_with_options::<STANDARD>(&mut buffer, &TRUNCATE);
assert_eq!(str::from_utf8(digits), Ok("1.2345"));

// rounding
const ROUND: Options = Options::builder()
    // round to the nearest number when writing less digits than present
    .round_mode(RoundMode::Round)
    // the maximum number of significant digits to write
    .max_significant_digits(num::NonZeroUsize::new(5))
    // build the options, panicking if they're invalid
    .build_strict();
const ROUND_SIZE: usize = ROUND.buffer_size_const::<f64, STANDARD>();
let mut buffer = [0u8; ROUND_SIZE];
let digits = value.to_lexical_with_options::<STANDARD>(&mut buffer, &ROUND);
assert_eq!(str::from_utf8(digits), Ok("1.2346"));
# }
```

```rust
fn round_mode(self: Self, round_mode: RoundMode) -> Self
```



