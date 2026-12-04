**lexical_parse_float > options > OptionsBuilder**

# Module: options::OptionsBuilder

## Contents

**Functions**

- [`build_strict`](#build_strict) - Build the [`Options`] struct, panicking if the builder is invalid.
- [`decimal_point`](#decimal_point) - Set the character to separate the integer from the fraction components.
- [`exponent`](#exponent) - Set the character to designate the exponent component of a float.
- [`get_inf_string`](#get_inf_string) - Get the short string representation for `Infinity`.
- [`inf_string`](#inf_string) - Set the short string representation for `Infinity`.
- [`infinity_string`](#infinity_string) - Set the long string representation for `Infinity`.
- [`is_valid`](#is_valid) - Check if the builder state is valid.
- [`nan_string`](#nan_string) - Set the string representation for `NaN`.

---

## lexical_parse_float::options::OptionsBuilder::build_strict

*Function*

Build the [`Options`] struct, panicking if the builder is invalid.

# Panics

If the built options are not valid. This should always
be used within a const context to avoid panics at runtime.

```rust
fn build_strict(self: &Self) -> Options
```



## lexical_parse_float::options::OptionsBuilder::decimal_point

*Function*

Set the character to separate the integer from the fraction components.

Any non-control character is valid, but `\t` to `\r` are also valid.
The full range is `[0x09, 0x0D]` and `[0x20, 0x7F]`. Defaults to `.`.

# Examples

```rust
use lexical_parse_float::options::Options;

const OPTIONS: Options = Options::builder()
    .exponent(b',')
    .build_strict();
assert_eq!(OPTIONS.exponent(), b',');
```

```rust
fn decimal_point(self: Self, decimal_point: u8) -> Self
```



## lexical_parse_float::options::OptionsBuilder::exponent

*Function*

Set the character to designate the exponent component of a float.

Any non-control character is valid, but `\t` to `\r` are also valid.
The full range is `[0x09, 0x0D]` and `[0x20, 0x7F]`. Defaults to `e`.

# Examples

```rust
use lexical_parse_float::options::Options;

const OPTIONS: Options = Options::builder()
    .exponent(b'^')
    .build_strict();
assert_eq!(OPTIONS.exponent(), b'^');
```

```rust
fn exponent(self: Self, exponent: u8) -> Self
```



## lexical_parse_float::options::OptionsBuilder::get_inf_string

*Function*

Get the short string representation for `Infinity`.

The first character must start with `I` or `i` and all characters must
be valid ASCII letters (`A-Z` or `a-z`). Defaults to `inf`.

# Examples

```rust
use lexical_parse_float::Options;

let builder = Options::builder();
assert_eq!(builder.get_inf_string(), Some("inf".as_bytes()));
```

```rust
fn get_inf_string(self: &Self) -> Option<&'static [u8]>
```



## lexical_parse_float::options::OptionsBuilder::inf_string

*Function*

Set the short string representation for `Infinity`.

The first character must start with `I` or `i` and all characters must
be valid ASCII letters (`A-Z` or `a-z`). If set to `None`, then parsing
[`Infinity`][f64::INFINITY] returns an error. Defaults to `inf`.

# Examples

```rust
use lexical_parse_float::Options;

const OPTIONS: Options = Options::builder()
    .inf_string(Some(b"Infinity"))
    .build_strict();
assert_eq!(OPTIONS.inf_string(), Some(b"Infinity".as_ref()));
```

Panics

Setting a value with more than 50 elements or one that is longer than
[`infinity_string`] will panic at runtime. You should always build
the format using [`build_strict`] or checking [`is_valid`] prior to
using the format, to avoid unexpected panics.

[`infinity_string`]: Self::infinity_string
[`build_strict`]: Self::build_strict
[`is_valid`]: Self::is_valid

```rust
fn inf_string(self: Self, inf_string: Option<&'static [u8]>) -> Self
```



## lexical_parse_float::options::OptionsBuilder::infinity_string

*Function*

Set the long string representation for `Infinity`.

The first character must start with `I` or `i` and all characters must
be valid ASCII letters (`A-Z` or `a-z`). If set to `None`, then parsing
[`Infinity`][f64::INFINITY] returns an error. Defaults to `infinity`.

# Examples

```rust
use lexical_parse_float::Options;

const OPTIONS: Options = Options::builder()
    .infinity_string(Some(b"Infinity"))
    .build_strict();
assert_eq!(OPTIONS.infinity_string(), Some(b"Infinity".as_ref()));
```

Panics

Setting a value with more than 50 elements or one that is shorter than
[`inf_string`] will panic at runtime. You should always build the format
using [`build_strict`] or checking [`is_valid`] prior to
using the format, to avoid unexpected panics.

[`inf_string`]: Self::inf_string
[`build_strict`]: Self::build_strict
[`is_valid`]: Self::is_valid

```rust
fn infinity_string(self: Self, infinity_string: Option<&'static [u8]>) -> Self
```



## lexical_parse_float::options::OptionsBuilder::is_valid

*Function*

Check if the builder state is valid.

```rust
fn is_valid(self: &Self) -> bool
```



## lexical_parse_float::options::OptionsBuilder::nan_string

*Function*

Set the string representation for `NaN`.

The first character must start with `N` or `n` and all characters must
be valid ASCII letters (`A-Z` or `a-z`). If set to `None`, then parsing
[`NaN`][f64::NAN] returns an error. Defaults to `NaN`.

# Examples

```rust
use lexical_parse_float::Options;

const OPTIONS: Options = Options::builder()
    .nan_string(Some(b"nan"))
    .build_strict();
assert_eq!(OPTIONS.nan_string(), Some(b"nan".as_ref()));
```

Panics

Setting a value with more than 50 elements will panic at runtime. You
should always build the format using [`build_strict`] or checking
[`is_valid`] prior to using the format, to avoid unexpected panics.

[`build_strict`]: Self::build_strict
[`is_valid`]: Self::is_valid

```rust
fn nan_string(self: Self, nan_string: Option<&'static [u8]>) -> Self
```



