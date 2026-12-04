**lexical_util > format_builder > NumberFormatBuilder**

# Module: format_builder::NumberFormatBuilder

## Contents

**Functions**

- [`base_prefix`](#base_prefix) - Set the optional character for the base prefix.
- [`base_suffix`](#base_suffix) - Set the optional character for the base suffix.
- [`build_strict`](#build_strict) - Build the packed number format, panicking if the builder is invalid.
- [`build_unchecked`](#build_unchecked) - Create 128-bit, packed number format struct from builder options.
- [`case_sensitive_base_prefix`](#case_sensitive_base_prefix) - Set if base prefixes are case-sensitive.
- [`case_sensitive_base_suffix`](#case_sensitive_base_suffix) - Set if base suffixes are case-sensitive.
- [`case_sensitive_exponent`](#case_sensitive_exponent) - Set if exponent characters are case-sensitive.
- [`case_sensitive_special`](#case_sensitive_special) - Set if special (non-finite) values are case-sensitive.
- [`digit_separator`](#digit_separator) - Set the digit separator for the number format.
- [`exponent_base`](#exponent_base) - Set the radix for the exponent.
- [`exponent_consecutive_digit_separator`](#exponent_consecutive_digit_separator) - Set if multiple consecutive exponent digit separators are allowed.
- [`exponent_internal_digit_separator`](#exponent_internal_digit_separator) - Set if digit separators are allowed between exponent digits.
- [`exponent_leading_digit_separator`](#exponent_leading_digit_separator) - Set if a digit separator is allowed before any exponent digits.
- [`exponent_radix`](#exponent_radix) - Set the radix for exponent digits.
- [`exponent_trailing_digit_separator`](#exponent_trailing_digit_separator) - Set if a digit separator is allowed after any exponent digits.
- [`fraction_consecutive_digit_separator`](#fraction_consecutive_digit_separator) - Set if multiple consecutive fraction digit separators are allowed.
- [`fraction_internal_digit_separator`](#fraction_internal_digit_separator) - Set if digit separators are allowed between fraction digits.
- [`fraction_leading_digit_separator`](#fraction_leading_digit_separator) - Set if a digit separator is allowed before any fraction digits.
- [`fraction_trailing_digit_separator`](#fraction_trailing_digit_separator) - Set if a digit separator is allowed after any fraction digits.
- [`get_base_prefix`](#get_base_prefix) - Get the optional character for the base prefix.
- [`get_base_suffix`](#get_base_suffix) - Get the optional character for the base suffix.
- [`get_case_sensitive_base_prefix`](#get_case_sensitive_base_prefix) - Get if base prefixes are case-sensitive.
- [`get_case_sensitive_base_suffix`](#get_case_sensitive_base_suffix) - Get if base suffixes are case-sensitive.
- [`get_case_sensitive_exponent`](#get_case_sensitive_exponent) - Get if exponent characters are case-sensitive.
- [`get_case_sensitive_special`](#get_case_sensitive_special) - Get if special (non-finite) values are case-sensitive.
- [`get_digit_separator`](#get_digit_separator) - Get the digit separator for the number format.
- [`get_exponent_base`](#get_exponent_base) - Get the radix for the exponent.
- [`get_exponent_consecutive_digit_separator`](#get_exponent_consecutive_digit_separator) - Get if multiple consecutive exponent digit separators are allowed.
- [`get_exponent_internal_digit_separator`](#get_exponent_internal_digit_separator) - Get if digit separators are allowed between exponent digits.
- [`get_exponent_leading_digit_separator`](#get_exponent_leading_digit_separator) - Get if a digit separator is allowed before any exponent digits.
- [`get_exponent_radix`](#get_exponent_radix) - Get the radix for exponent digits.
- [`get_exponent_trailing_digit_separator`](#get_exponent_trailing_digit_separator) - Get if a digit separator is allowed after any exponent digits.
- [`get_fraction_consecutive_digit_separator`](#get_fraction_consecutive_digit_separator) - Get if multiple consecutive fraction digit separators are allowed.
- [`get_fraction_internal_digit_separator`](#get_fraction_internal_digit_separator) - Get if digit separators are allowed between fraction digits.
- [`get_fraction_leading_digit_separator`](#get_fraction_leading_digit_separator) - Get if a digit separator is allowed before any fraction digits.
- [`get_fraction_trailing_digit_separator`](#get_fraction_trailing_digit_separator) - Get if a digit separator is allowed after any fraction digits.
- [`get_integer_consecutive_digit_separator`](#get_integer_consecutive_digit_separator) - Get if multiple consecutive integer digit separators are allowed.
- [`get_integer_internal_digit_separator`](#get_integer_internal_digit_separator) - Get if digit separators are allowed between integer digits.
- [`get_integer_leading_digit_separator`](#get_integer_leading_digit_separator) - Get if a digit separator is allowed before any integer digits.
- [`get_integer_trailing_digit_separator`](#get_integer_trailing_digit_separator) - Get if a digit separator is allowed after any integer digits.
- [`get_mantissa_radix`](#get_mantissa_radix) - Get the radix for mantissa digits.
- [`get_no_exponent_notation`](#get_no_exponent_notation) - Get if exponent notation is not allowed.
- [`get_no_exponent_without_fraction`](#get_no_exponent_without_fraction) - Get if an exponent without fraction is not allowed.
- [`get_no_float_leading_zeros`](#get_no_float_leading_zeros) - Get if leading zeros before a float are not allowed.
- [`get_no_integer_leading_zeros`](#get_no_integer_leading_zeros) - Get if leading zeros before an integer are not allowed.
- [`get_no_positive_exponent_sign`](#get_no_positive_exponent_sign) - Get if a positive sign before the exponent is not allowed.
- [`get_no_positive_mantissa_sign`](#get_no_positive_mantissa_sign) - Get if a positive sign before the mantissa is not allowed.
- [`get_no_special`](#get_no_special) - Get if special (non-finite) values are not allowed.
- [`get_required_exponent_digits`](#get_required_exponent_digits) - Get if digits are required after the exponent character, if the exponent
- [`get_required_exponent_notation`](#get_required_exponent_notation) - Get if exponent notation is required.
- [`get_required_exponent_sign`](#get_required_exponent_sign) - Get if a sign symbol before the exponent is required.
- [`get_required_fraction_digits`](#get_required_fraction_digits) - Get if digits are required after the decimal point, if the decimal point
- [`get_required_integer_digits`](#get_required_integer_digits) - Get if digits are required before the decimal point.
- [`get_required_mantissa_digits`](#get_required_mantissa_digits) - Get if at least 1 significant digit is required.
- [`get_required_mantissa_sign`](#get_required_mantissa_sign) - Get if a sign symbol before the mantissa is required.
- [`get_special_digit_separator`](#get_special_digit_separator) - Get if any digit separators are allowed in special (non-finite) values.
- [`integer_consecutive_digit_separator`](#integer_consecutive_digit_separator) - Set if multiple consecutive integer digit separators are allowed.
- [`integer_internal_digit_separator`](#integer_internal_digit_separator) - Set if digit separators are allowed between integer digits.
- [`integer_leading_digit_separator`](#integer_leading_digit_separator) - Set if a digit separator is allowed before any integer digits.
- [`integer_trailing_digit_separator`](#integer_trailing_digit_separator) - Set if a digit separator is allowed after any integer digits.
- [`mantissa_radix`](#mantissa_radix) - Set the radix for mantissa digits.
- [`no_exponent_notation`](#no_exponent_notation) - Set if exponent notation is not allowed.
- [`no_exponent_without_fraction`](#no_exponent_without_fraction) - Set if an exponent without fraction is not allowed.
- [`no_float_leading_zeros`](#no_float_leading_zeros) - Set if leading zeros before a float are not allowed.
- [`no_integer_leading_zeros`](#no_integer_leading_zeros) - Set if leading zeros before an integer are not allowed.
- [`no_positive_exponent_sign`](#no_positive_exponent_sign) - Set if a positive sign before the exponent is not allowed.
- [`no_positive_mantissa_sign`](#no_positive_mantissa_sign) - Set if a positive sign before the mantissa is not allowed.
- [`no_special`](#no_special) - Set if special (non-finite) values are not allowed.
- [`required_exponent_digits`](#required_exponent_digits) - Set if digits are required after the exponent character, if the exponent
- [`required_exponent_notation`](#required_exponent_notation) - Set if exponent notation is required.
- [`required_exponent_sign`](#required_exponent_sign) - Set if a sign symbol before the exponent is required.
- [`required_fraction_digits`](#required_fraction_digits) - Set if digits are required after the decimal point, if the decimal point
- [`required_integer_digits`](#required_integer_digits) - Set if digits are required before the decimal point.
- [`required_mantissa_digits`](#required_mantissa_digits) - Set if at least 1 significant digit is required.
- [`required_mantissa_sign`](#required_mantissa_sign) - Set if a sign symbol before the mantissa is required.
- [`special_digit_separator`](#special_digit_separator) - Set if any digit separators are allowed in special (non-finite) values.

---

## lexical_util::format_builder::NumberFormatBuilder::base_prefix

*Function*

Set the optional character for the base prefix.

This character will come after a leading zero, so for example
setting the base prefix to `x` means that a leading `0x` will
be ignore, if present. Defaults to [`None`], or no base prefix
allowed.

# Examples

Using a base prefix of `x`.

| Input | Valid? |
|:-:|:-:|
| `0x1` | ✔️ |
| `x1` | ❌ |
| `1` | ✔️ |
| `1x` | ❌ |
| `1x1` | ❌ |

# Used For

- Parse Float
- Parse Integer

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .base_prefix(num::NonZeroU8::new(b'x'))
    .build_strict();
assert_eq!(parse_with_options::<f64, FORMAT>(b"0x1", &PF_OPTS), Ok(1.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"x1", &PF_OPTS), Err(Error::InvalidDigit(0)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1", &PF_OPTS), Ok(1.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1x", &PF_OPTS), Err(Error::InvalidDigit(1)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1x1", &PF_OPTS), Err(Error::InvalidDigit(1)));

assert_eq!(parse_with_options::<i64, FORMAT>(b"0x1", &PI_OPTS), Ok(1));
assert_eq!(parse_with_options::<i64, FORMAT>(b"x1", &PI_OPTS), Err(Error::InvalidDigit(0)));
assert_eq!(parse_with_options::<i64, FORMAT>(b"1", &PI_OPTS), Ok(1));
assert_eq!(parse_with_options::<i64, FORMAT>(b"1x", &PI_OPTS), Err(Error::InvalidDigit(1)));
assert_eq!(parse_with_options::<i64, FORMAT>(b"1x1", &PI_OPTS), Err(Error::InvalidDigit(1)));
```
-->

```rust
fn base_prefix(self: Self, base_prefix: OptionU8) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::base_suffix

*Function*

Set the optional character for the base suffix.

This character will at the end of the buffer, so for example
setting the base prefix to `x` means that a trailing `x` will
be ignored, if present. Defaults to [`None`], or no base suffix
allowed.

# Examples

Using a base suffix of `x`.

| Input | Valid? |
|:-:|:-:|
| `1` | ✔️ |
| `1x` | ✔️ |
| `1d` | ❌ |

# Used For

- Parse Float
- Parse Integer

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .base_suffix(num::NonZeroU8::new(b'x'))
    .build_strict();
assert_eq!(parse_with_options::<f64, FORMAT>(b"0x1", &PF_OPTS), Err(Error::InvalidDigit(2)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"x1", &PF_OPTS), Err(Error::InvalidDigit(0)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1", &PF_OPTS), Ok(1.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1x", &PF_OPTS), Ok(1.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1x1", &PF_OPTS), Err(Error::InvalidDigit(2)));

assert_eq!(parse_with_options::<i64, FORMAT>(b"0x1", &PI_OPTS), Err(Error::InvalidDigit(2)));
assert_eq!(parse_with_options::<i64, FORMAT>(b"x1", &PI_OPTS), Err(Error::InvalidDigit(0)));
assert_eq!(parse_with_options::<i64, FORMAT>(b"1", &PI_OPTS), Ok(1));
assert_eq!(parse_with_options::<i64, FORMAT>(b"1x", &PI_OPTS), Ok(1));
assert_eq!(parse_with_options::<i64, FORMAT>(b"1x1", &PI_OPTS), Err(Error::InvalidDigit(2)));
```
-->

```rust
fn base_suffix(self: Self, base_suffix: OptionU8) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::build_strict

*Function*

Build the packed number format, panicking if the builder is invalid.

# Panics

If the built format is not valid. This should always
be used within a const context to avoid panics at runtime.

```rust
fn build_strict(self: &Self) -> u128
```



## lexical_util::format_builder::NumberFormatBuilder::build_unchecked

*Function*

Create 128-bit, packed number format struct from builder options.

<div class="warning">

This function will never fail. It is up to the caller to ensure the
format is valid using [`NumberFormat::is_valid`].

</div>

[`NumberFormat::is_valid`]: crate::NumberFormat::is_valid

```rust
fn build_unchecked(self: &Self) -> u128
```



## lexical_util::format_builder::NumberFormatBuilder::case_sensitive_base_prefix

*Function*

Set if base prefixes are case-sensitive.

If set to [`true`], then the base prefix `x` would be considered the
different from `X`. Defaults to [`false`].

# Examples

Using a base prefix of `x`.

| Input | Valid? |
|:-:|:-:|
| `0x1` | ✔️ |
| `0X1` | ❌ |
| `1` | ✔️ |
| `1x` | ❌ |

# Used For

- Parse Float
- Parse Integer

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .base_prefix(num::NonZeroU8::new(b'x'))
    .case_sensitive_base_prefix(true)
    .build_strict();
assert_eq!(parse_with_options::<f64, FORMAT>(b"0x1", &PF_OPTS), Ok(1.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"0X1", &PF_OPTS), Err(Error::InvalidDigit(1)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1", &PF_OPTS), Ok(1.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1x", &PF_OPTS), Err(Error::InvalidDigit(1)));

assert_eq!(parse_with_options::<i64, FORMAT>(b"0x1", &PI_OPTS), Ok(1));
assert_eq!(parse_with_options::<i64, FORMAT>(b"0X1", &PI_OPTS), Err(Error::InvalidDigit(1)));
assert_eq!(parse_with_options::<i64, FORMAT>(b"1", &PI_OPTS), Ok(1));
assert_eq!(parse_with_options::<i64, FORMAT>(b"1x", &PI_OPTS), Err(Error::InvalidDigit(1)));
```
-->

```rust
fn case_sensitive_base_prefix(self: Self, flag: bool) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::case_sensitive_base_suffix

*Function*

Set if base suffixes are case-sensitive.

If set to [`true`], then the base suffix `x` would be considered the
different from `X`. Defaults to [`false`].

# Examples

Using a base prefix of `x`.

| Input | Valid? |
|:-:|:-:|
| `1` | ✔️ |
| `1x` | ✔️ |
| `1X` | ❌ |
| `1d` | ❌ |

# Used For

- Parse Float
- Parse Integer

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .base_suffix(num::NonZeroU8::new(b'x'))
    .case_sensitive_base_suffix(true)
    .build_strict();
assert_eq!(parse_with_options::<f64, FORMAT>(b"0x1", &PF_OPTS), Err(Error::InvalidDigit(2)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1", &PF_OPTS), Ok(1.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1x", &PF_OPTS), Ok(1.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1X", &PF_OPTS), Err(Error::InvalidDigit(1)));

assert_eq!(parse_with_options::<i64, FORMAT>(b"0x1", &PI_OPTS), Err(Error::InvalidDigit(2)));
assert_eq!(parse_with_options::<i64, FORMAT>(b"1", &PI_OPTS), Ok(1));
assert_eq!(parse_with_options::<i64, FORMAT>(b"1x", &PI_OPTS), Ok(1));
assert_eq!(parse_with_options::<i64, FORMAT>(b"1X", &PI_OPTS), Err(Error::InvalidDigit(1)));
```
-->

```rust
fn case_sensitive_base_suffix(self: Self, flag: bool) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::case_sensitive_exponent

*Function*

Set if exponent characters are case-sensitive.

If set to [`true`], then the exponent character `e` would be considered
the different from `E`. Defaults to [`false`].

# Examples

| Input | Valid? |
|:-:|:-:|
| `1.1` | ✔️ |
| `1.1e3` | ✔️ |
| `1.1E3` | ❌ |

# Used For

- Parse Float

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .case_sensitive_exponent(true)
    .build_strict();
assert_eq!(parse_with_options::<f64, FORMAT>(b"1", &PF_OPTS), Ok(1.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.0e3", &PF_OPTS), Ok(1.0e3));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.0E3", &PF_OPTS), Err(Error::InvalidDigit(3)));
```
-->

```rust
fn case_sensitive_exponent(self: Self, flag: bool) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::case_sensitive_special

*Function*

Set if special (non-finite) values are case-sensitive.

If set to [`true`], then `NaN` and `nan` are treated as the same value
([Not a Number][f64::NAN]). Defaults to [`false`].

# Examples

| Input | Valid? |
|:-:|:-:|
| `nan` | ❌ |
| `NaN` | ✔️ |
| `inf` | ✔️ |
| `Inf` | ❌ |

# Used For

- Parse Float

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .case_sensitive_special(true)
    .build_strict();
assert_eq!(parse::<f64>(b"nan").map(|x| x.is_nan()), Ok(true));
assert_eq!(parse::<f64>(b"NaN").map(|x| x.is_nan()), Ok(true));
assert_eq!(parse::<f64>(b"inf"), Ok(f64::INFINITY));
assert_eq!(parse::<f64>(b"Inf"), Ok(f64::INFINITY));
assert_eq!(parse::<f64>(b"1.1e3"), Ok(1.1e3));

assert_eq!(parse_with_options::<f64, FORMAT>(b"nan", &PF_OPTS), Err(Error::InvalidDigit(0)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"NaN", &PF_OPTS).map(|x| x.is_nan()), Ok(true));
assert_eq!(parse_with_options::<f64, FORMAT>(b"inf", &PF_OPTS), Ok(f64::INFINITY));
assert_eq!(parse_with_options::<f64, FORMAT>(b"Inf", &PF_OPTS), Err(Error::InvalidDigit(0)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e3", &PF_OPTS), Ok(1.1e3));
```
-->

```rust
fn case_sensitive_special(self: Self, flag: bool) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::digit_separator

*Function*

Set the digit separator for the number format.

Digit separators are frequently used in number literals to group
digits: `1,000,000` is a lot more readable than `1000000`, but
the `,` characters should be ignored in the parsing of the number.

Defaults to [`None`], or no digit separators allowed.

# Examples

Using a digit separator of `_` (note that the validity
oh where a digit separator can appear depends on the other digit
separator flags).

| Input | Valid? |
|:-:|:-:|
| `1` | ✔️ |
| `1_4` | ✔️ |
| `+_14` | ✔️ |
| `+14e3_5` | ✔️ |
| `1_d` | ❌ |

# Used For

- Parse Float
- Parse Integer

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .digit_separator(num::NonZeroU8::new(b'_'))
    .leading_digit_separator(true)
    .internal_digit_separator(true)
    .trailing_digit_separator(true)
    .build_strict();
assert_eq!(parse_with_options::<f64, FORMAT>(b"1", &PF_OPTS), Ok(1.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1_4", &PF_OPTS), Ok(14.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"+_14", &PF_OPTS), Ok(14.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"+14e3_5", &PF_OPTS), Ok(14e35));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1_d", &PF_OPTS), Err(Error::InvalidDigit(2)));

assert_eq!(parse_with_options::<i64, FORMAT>(b"1_4", &PI_OPTS), Ok(14));
assert_eq!(parse_with_options::<i64, FORMAT>(b"+_14", &PI_OPTS), Ok(14));
assert_eq!(parse_with_options::<i64, FORMAT>(b"1_d", &PI_OPTS), Err(Error::InvalidDigit(2)));
```
-->

```rust
fn digit_separator(self: Self, character: OptionU8) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::exponent_base

*Function*

Set the radix for the exponent.

For example, in `1.234e3`, it means `1.234 * 10^3`, and the exponent
base here is 10. Some programming languages, like C, support hex floats
with an exponent base of 2, for example `0x1.8p3`, or `1.5 * 2^3`.
Defaults to `10`.

# Used For

- Parse Float
- Parse Integer

```rust
fn exponent_base(self: Self, base: OptionU8) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::exponent_consecutive_digit_separator

*Function*

Set if multiple consecutive exponent digit separators are allowed.

That is, using `_` as a digit separator `__` would be allowed where any
digit separators (leading, trailing, internal) are allowed in the
exponent. Defaults to [`false`].

# Examples

Using a digit separator of `_` with only internal exponent digit
separators being valid.

| Input | Valid? |
|:-:|:-:|
| `1.1e1` | ✔️ |
| `1.1e_` | ❌ |
| `1.1e1_1` | ✔️ |
| `1.1e1__1` | ✔️ |
| `1.1e1_` | ❌ |
| `1.1e_1` | ❌ |

# Used For

- Parse Float

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .digit_separator(num::NonZeroU8::new(b'_'))
    .exponent_internal_digit_separator(true)
    .exponent_consecutive_digit_separator(true)
    .build_strict();
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e1", &PF_OPTS), Ok(11.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e_", &PF_OPTS), Err(Error::EmptyExponent(4)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e1_1", &PF_OPTS), Ok(1.1e11));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e1__1", &PF_OPTS), Ok(1.1e11));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e1_", &PF_OPTS), Err(Error::InvalidDigit(5)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e_1", &PF_OPTS), Err(Error::EmptyExponent(4)));
```
-->

```rust
fn exponent_consecutive_digit_separator(self: Self, flag: bool) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::exponent_internal_digit_separator

*Function*

Set if digit separators are allowed between exponent digits.

This will not consider an input of only the digit separator
to be a valid separator: the digit separator must be surrounded by
digits. Defaults to [`false`].

# Examples

Using a digit separator of `_`.

| Input | Valid? |
|:-:|:-:|
| `1.1e1` | ✔️ |
| `1.1e_` | ❌ |
| `1.1e1_1` | ✔️ |
| `1.1e1_` | ❌ |
| `1.1e_1` | ❌ |

# Used For

- Parse Float

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .digit_separator(num::NonZeroU8::new(b'_'))
    .exponent_internal_digit_separator(true)
    .build_strict();
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e1", &PF_OPTS), Ok(11.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e_", &PF_OPTS), Err(Error::EmptyExponent(4)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e1_1", &PF_OPTS), Ok(1.1e11));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e1_", &PF_OPTS), Err(Error::InvalidDigit(5)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e_1", &PF_OPTS), Err(Error::EmptyExponent(4)));
```
-->

```rust
fn exponent_internal_digit_separator(self: Self, flag: bool) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::exponent_leading_digit_separator

*Function*

Set if a digit separator is allowed before any exponent digits.

This will consider an input of only the digit separator
to be a identical to empty input. Defaults to [`false`].

# Examples

Using a digit separator of `_`.

| Input | Valid? |
|:-:|:-:|
| `1.1e1` | ✔️ |
| `1.1e_` | ❌ |
| `1.1e1_1` | ❌ |
| `1.1e1_` | ❌ |
| `1.1e_1` | ✔️ |

# Used For

- Parse Float

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .digit_separator(num::NonZeroU8::new(b'_'))
    .exponent_leading_digit_separator(true)
    .build_strict();
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e1", &PF_OPTS), Ok(11.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e_", &PF_OPTS), Err(Error::EmptyExponent(5)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e1_1", &PF_OPTS), Err(Error::InvalidDigit(5)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e1_", &PF_OPTS), Err(Error::InvalidDigit(5)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e_1", &PF_OPTS), Ok(11.0));
```
-->

```rust
fn exponent_leading_digit_separator(self: Self, flag: bool) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::exponent_radix

*Function*

Set the radix for exponent digits.

This is only used for the exponent digits. We assume the radix for the
significant digits ([`mantissa_radix`][Self::mantissa_radix]) is 10 as
is the exponent base. Defaults to `10`.

| Radix | String | Number |
|:-:|:-:|:-:|
| 2 | "1.234^1100" | 1.234e9 |
| 3 | "1.234^110" | 1.234e9 |
| 8 | "1.234^14" | 1.234e9 |
| 10 | "1.234^12" | 1.234e9 |
| 16 | "1.234^c" | 1.234e9 |
| 31 | "1.234^c" | 1.234e9 |

# Used For

- Parse Float
- Parse Integer

<!-- TEST
```rust
macro_rules! exp_radix {
    ($exp:literal) => {
        NumberFormatBuilder::new()
            .mantissa_radix(10)
            .exponent_base(num::NonZeroU8::new(10))
            .exponent_radix(num::NonZeroU8::new($exp))
            .build_strict()
    };
}
const BASE2: u128 = exp_radix!(2);
const BASE3: u128 = exp_radix!(3);
const BASE8: u128 = exp_radix!(8);
const BASE10: u128 = exp_radix!(10);
const BASE16: u128 = exp_radix!(16);
const BASE31: u128 = exp_radix!(31);
const PF_RDX: ParseFloatOptions = ParseFloatOptions::from_radix(16);
const WF_RDX: WriteFloatOptions = WriteFloatOptions::from_radix(16);

assert_eq!(parse_with_options::<f64, BASE2>(b"1.234^1100", &PF_RDX), Ok(1234e9));
assert_eq!(parse_with_options::<f64, BASE3>(b"1.234^110", &PF_RDX), Ok(1234e9));
assert_eq!(parse_with_options::<f64, BASE8>(b"1.234^14", &PF_RDX), Ok(1234e9));
assert_eq!(parse_with_options::<f64, BASE10>(b"1.234^12", &PF_RDX), Ok(1234e9));
assert_eq!(parse_with_options::<f64, BASE16>(b"1.234^c", &PF_RDX), Ok(1234e9));
assert_eq!(parse_with_options::<f64, BASE31>(b"1.234^c", &PF_RDX), Ok(1234e9));

let mut buffer = [0u8; BUFFER_SIZE];
assert_eq!(write_with_options::<f64, BASE2>(1234e9, &mut buffer, &WF_RDX), b"1.234^1100");
assert_eq!(write_with_options::<f64, BASE3>(1234e9, &mut buffer, &WF_RDX), b"1.234^110");
assert_eq!(write_with_options::<f64, BASE8>(1234e9, &mut buffer, &WF_RDX), b"1.234^14");
assert_eq!(write_with_options::<f64, BASE10>(1234e9, &mut buffer, &WF_RDX), b"1.234^12");
assert_eq!(write_with_options::<f64, BASE16>(1234e9, &mut buffer, &WF_RDX), b"1.234^C");
assert_eq!(write_with_options::<f64, BASE31>(1234e9, &mut buffer, &WF_RDX), b"1.234^C");
```
-->

```rust
fn exponent_radix(self: Self, radix: OptionU8) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::exponent_trailing_digit_separator

*Function*

Set if a digit separator is allowed after any exponent digits.

This will consider an input of only the digit separator
to be a identical to empty input. Defaults to [`false`].

# Examples

Using a digit separator of `_`.

| Input | Valid? |
|:-:|:-:|
| `1.1e1` | ✔️ |
| `1.1e_` | ❌ |
| `1.1e1_1` | ❌ |
| `1.1e1_` | ✔️ |
| `1.1e_1` | ❌ |

# Used For

- Parse Float

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .digit_separator(num::NonZeroU8::new(b'_'))
    .exponent_trailing_digit_separator(true)
    .build_strict();
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e1", &PF_OPTS), Ok(11.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e_", &PF_OPTS), Err(Error::EmptyExponent(5)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e1_1", &PF_OPTS), Err(Error::InvalidDigit(5)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e1_", &PF_OPTS), Ok(11.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e_1", &PF_OPTS), Err(Error::EmptyExponent(4)));
```
-->

```rust
fn exponent_trailing_digit_separator(self: Self, flag: bool) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::fraction_consecutive_digit_separator

*Function*

Set if multiple consecutive fraction digit separators are allowed.

That is, using `_` as a digit separator `__` would be allowed where any
digit separators (leading, trailing, internal) are allowed in the
fraction. Defaults to [`false`].

# Examples

Using a digit separator of `_` with only internal fraction digit
separators being valid.

| Input | Valid? |
|:-:|:-:|
| `1.1` | ✔️ |
| `1._` | ❌ |
| `1.1_1` | ✔️ |
| `1.1__1` | ✔️ |
| `1.1_` | ❌ |
| `1._1` | ❌ |

# Used For

- Parse Float

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .digit_separator(num::NonZeroU8::new(b'_'))
    .fraction_internal_digit_separator(true)
    .fraction_consecutive_digit_separator(true)
    .build_strict();
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1", &PF_OPTS), Ok(1.1));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1._", &PF_OPTS), Err(Error::InvalidDigit(2)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1_1", &PF_OPTS), Ok(1.11));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1__1", &PF_OPTS), Ok(1.11));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1_", &PF_OPTS), Err(Error::InvalidDigit(3)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1._1", &PF_OPTS), Err(Error::InvalidDigit(2)));
```
-->

```rust
fn fraction_consecutive_digit_separator(self: Self, flag: bool) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::fraction_internal_digit_separator

*Function*

Set if digit separators are allowed between fraction digits.

This will not consider an input of only the digit separator
to be a valid separator: the digit separator must be surrounded by
digits. Defaults to [`false`].

# Examples

Using a digit separator of `_`.

| Input | Valid? |
|:-:|:-:|
| `1.1` | ✔️ |
| `1._` | ❌ |
| `1.1_1` | ✔️ |
| `1.1_` | ❌ |
| `1._1` | ❌ |

# Used For

- Parse Float

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .digit_separator(num::NonZeroU8::new(b'_'))
    .fraction_internal_digit_separator(true)
    .build_strict();
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1", &PF_OPTS), Ok(1.1));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1._", &PF_OPTS), Err(Error::InvalidDigit(2)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1_1", &PF_OPTS), Ok(1.11));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1_", &PF_OPTS), Err(Error::InvalidDigit(3)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1._1", &PF_OPTS), Err(Error::InvalidDigit(2)));
```
-->

```rust
fn fraction_internal_digit_separator(self: Self, flag: bool) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::fraction_leading_digit_separator

*Function*

Set if a digit separator is allowed before any fraction digits.

This will consider an input of only the digit separator
to be a identical to empty input. Defaults to [`false`].

# Examples

Using a digit separator of `_`.

| Input | Valid? |
|:-:|:-:|
| `1.1` | ✔️ |
| `1._` | ✔️ |
| `1.1_1` | ❌ |
| `1.1_` | ❌ |
| `1._1` | ✔️ |

# Used For

- Parse Float

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .digit_separator(num::NonZeroU8::new(b'_'))
    .fraction_leading_digit_separator(true)
    .build_strict();
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1", &PF_OPTS), Ok(1.1));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1._", &PF_OPTS), Ok(1.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1_1", &PF_OPTS), Err(Error::InvalidDigit(3)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1_", &PF_OPTS), Err(Error::InvalidDigit(3)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1._1", &PF_OPTS), Ok(1.1));
```
-->

```rust
fn fraction_leading_digit_separator(self: Self, flag: bool) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::fraction_trailing_digit_separator

*Function*

Set if a digit separator is allowed after any fraction digits.

This will consider an input of only the digit separator
to be a identical to empty input. Defaults to [`false`].
# Examples

Using a digit separator of `_`.

| Input | Valid? |
|:-:|:-:|
| `1.1` | ✔️ |
| `1._` | ✔️ |
| `1.1_1` | ❌ |
| `1.1_` | ✔️ |
| `1._1` | ❌ |

# Used For

- Parse Float

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .digit_separator(num::NonZeroU8::new(b'_'))
    .fraction_trailing_digit_separator(true)
    .build_strict();
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1", &PF_OPTS), Ok(1.1));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1._", &PF_OPTS), Ok(1.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1_1", &PF_OPTS), Err(Error::InvalidDigit(3)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1._1", &PF_OPTS), Err(Error::InvalidDigit(2)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1_", &PF_OPTS), Ok(1.1));
```
-->

```rust
fn fraction_trailing_digit_separator(self: Self, flag: bool) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::get_base_prefix

*Function*

Get the optional character for the base prefix.

This character will come after a leading zero, so for example
setting the base prefix to `x` means that a leading `0x` will
be ignore, if present. Can only be modified with
[`feature`][crate#features] `power-of-two` or `radix` along with
`format`. Defaults to [`None`], or no base prefix allowed.

# Examples

Using a base prefix of `x`.

| Input | Valid? |
|:-:|:-:|
| `0x1` | ✔️ |
| `x1` | ❌ |
| `1` | ✔️ |
| `1x` | ❌ |
| `1x1` | ❌ |

# Used For

- Parse Float
- Parse Integer

```rust
fn get_base_prefix(self: &Self) -> OptionU8
```



## lexical_util::format_builder::NumberFormatBuilder::get_base_suffix

*Function*

Get the optional character for the base suffix.

This character will at the end of the buffer, so for example
setting the base prefix to `x` means that a trailing `x` will
be ignored, if present.  Can only be modified with
[`feature`][crate#features] `power-of-two` or `radix` along with
`format`. Defaults to [`None`], or no base suffix allowed.

# Examples

Using a base suffix of `x`.

| Input | Valid? |
|:-:|:-:|
| `1` | ✔️ |
| `1x` | ✔️ |
| `1d` | ❌ |

# Used For

- Parse Float
- Parse Integer

```rust
fn get_base_suffix(self: &Self) -> OptionU8
```



## lexical_util::format_builder::NumberFormatBuilder::get_case_sensitive_base_prefix

*Function*

Get if base prefixes are case-sensitive.

If set to [`true`], then the base prefix `x` would be considered the
different from `X`. Can only be modified with
[`feature`][crate#features] `power-of-two` or `radix` along with
`format`. Defaults to [`false`].

# Used For

- Parse Float
- Parse Integer

```rust
fn get_case_sensitive_base_prefix(self: &Self) -> bool
```



## lexical_util::format_builder::NumberFormatBuilder::get_case_sensitive_base_suffix

*Function*

Get if base suffixes are case-sensitive.

If set to [`true`], then the base suffix `x` would be considered the
different from `X`. Can only be modified with
[`feature`][crate#features] `power-of-two` or `radix` along with
`format`. Defaults to [`false`].

# Used For

- Parse Float
- Parse Integer

```rust
fn get_case_sensitive_base_suffix(self: &Self) -> bool
```



## lexical_util::format_builder::NumberFormatBuilder::get_case_sensitive_exponent

*Function*

Get if exponent characters are case-sensitive.

If set to [`true`], then the exponent character `e` would be considered
the different from `E`. Can only be modified with
[`feature`][crate#features] `format`. Defaults to [`false`].

# Used For

- Parse Float

```rust
fn get_case_sensitive_exponent(self: &Self) -> bool
```



## lexical_util::format_builder::NumberFormatBuilder::get_case_sensitive_special

*Function*

Get if special (non-finite) values are case-sensitive.

If set to [`true`], then `NaN` and `nan` are treated as the same value
([Not a Number][f64::NAN]). Can only be modified with
[`feature`][crate#features] `format`. Defaults to [`false`].

# Used For

- Parse Float

```rust
fn get_case_sensitive_special(self: &Self) -> bool
```



## lexical_util::format_builder::NumberFormatBuilder::get_digit_separator

*Function*

Get the digit separator for the number format.

Digit separators are frequently used in number literals to group
digits: `1,000,000` is a lot more readable than `1000000`, but
the `,` characters should be ignored in the parsing of the number.

Can only be modified with [`feature`][crate#features] `format`. Defaults
to [`None`], or no digit separators allowed.

# Examples

Using a digit separator of `_` (note that the validity
oh where a digit separator can appear depends on the other digit
separator flags).

| Input | Valid? |
|:-:|:-:|
| `1` | ✔️ |
| `1_4` | ✔️ |
| `+_14` | ✔️ |
| `+14e3_5` | ✔️ |
| `1_d` | ❌ |

# Used For

- Parse Float
- Parse Integer

```rust
fn get_digit_separator(self: &Self) -> OptionU8
```



## lexical_util::format_builder::NumberFormatBuilder::get_exponent_base

*Function*

Get the radix for the exponent.

For example, in `1.234e3`, it means `1.234 * 10^3`, and the exponent
base here is 10. Some programming languages, like C, support hex floats
with an exponent base of 2, for example `0x1.8p3`, or `1.5 * 2^3`.
Defaults to `10`. Can only be modified with [`feature`][crate#features]
`power-of-two` or `radix`. Defaults to `10`.

# Used For

- Parse Float
- Parse Integer

```rust
fn get_exponent_base(self: &Self) -> OptionU8
```



## lexical_util::format_builder::NumberFormatBuilder::get_exponent_consecutive_digit_separator

*Function*

Get if multiple consecutive exponent digit separators are allowed.

That is, using `_` as a digit separator `__` would be allowed where any
digit separators (leading, trailing, internal) are allowed in the
exponent. Can only be modified with [`feature`][crate#features]
`format`. Defaults to [`false`].

# Used For

- Parse Float

```rust
fn get_exponent_consecutive_digit_separator(self: &Self) -> bool
```



## lexical_util::format_builder::NumberFormatBuilder::get_exponent_internal_digit_separator

*Function*

Get if digit separators are allowed between exponent digits.

This will not consider an input of only the digit separator
to be a valid separator: the digit separator must be surrounded by
digits. Can only be modified with [`feature`][crate#features] `format`.
Defaults to [`false`].

# Examples

Using a digit separator of `_`.

| Input | Valid? |
|:-:|:-:|
| `1.1e1` | ✔️ |
| `1.1e_` | ❌ |
| `1.1e1_1` | ✔️ |
| `1.1e1_` | ❌ |
| `1.1e_1` | ❌ |

# Used For

- Parse Float

```rust
fn get_exponent_internal_digit_separator(self: &Self) -> bool
```



## lexical_util::format_builder::NumberFormatBuilder::get_exponent_leading_digit_separator

*Function*

Get if a digit separator is allowed before any exponent digits.

This will consider an input of only the digit separator
to be a identical to empty input. Can only be modified with
[`feature`][crate#features] `format`. Defaults to [`false`].

# Examples

Using a digit separator of `_`.

| Input | Valid? |
|:-:|:-:|
| `1.1e1` | ✔️ |
| `1.1e_` | ❌ |
| `1.1e1_1` | ❌ |
| `1.1e1_` | ❌ |
| `1.1e_1` | ✔️ |

# Used For

- Parse Float

```rust
fn get_exponent_leading_digit_separator(self: &Self) -> bool
```



## lexical_util::format_builder::NumberFormatBuilder::get_exponent_radix

*Function*

Get the radix for exponent digits.

This is only used for the exponent digits. We assume the radix for the
significant digits ([`get_mantissa_radix`][Self::get_mantissa_radix]) is
10 as is the exponent base. Defaults to `10`. Can only be modified with
[`feature`][crate#features] `power-of-two` or `radix`. Defaults to `10`.

| Radix | String | Number |
|:-:|:-:|:-:|
| 2 | "1.234^1100" | 1.234e9 |
| 3 | "1.234^110" | 1.234e9 |
| 8 | "1.234^14" | 1.234e9 |
| 10 | "1.234^12" | 1.234e9 |
| 16 | "1.234^c" | 1.234e9 |
| 31 | "1.234^c" | 1.234e9 |

# Used For

- Parse Float
- Parse Integer

```rust
fn get_exponent_radix(self: &Self) -> OptionU8
```



## lexical_util::format_builder::NumberFormatBuilder::get_exponent_trailing_digit_separator

*Function*

Get if a digit separator is allowed after any exponent digits.

This will consider an input of only the digit separator
to be a identical to empty input. Can only be modified with
[`feature`][crate#features] `format`. Defaults to [`false`].

# Examples

Using a digit separator of `_`.

| Input | Valid? |
|:-:|:-:|
| `1.1e1` | ✔️ |
| `1.1e_` | ❌ |
| `1.1e1_1` | ❌ |
| `1.1e1_` | ✔️ |
| `1.1e_1` | ❌ |

# Used For

- Parse Float

```rust
fn get_exponent_trailing_digit_separator(self: &Self) -> bool
```



## lexical_util::format_builder::NumberFormatBuilder::get_fraction_consecutive_digit_separator

*Function*

Get if multiple consecutive fraction digit separators are allowed.

That is, using `_` as a digit separator `__` would be allowed where any
digit separators (leading, trailing, internal) are allowed in the
fraction. Can only be modified with [`feature`][crate#features]
`format`. Defaults to [`false`].

# Used For

- Parse Float

```rust
fn get_fraction_consecutive_digit_separator(self: &Self) -> bool
```



## lexical_util::format_builder::NumberFormatBuilder::get_fraction_internal_digit_separator

*Function*

Get if digit separators are allowed between fraction digits.

This will not consider an input of only the digit separator
to be a valid separator: the digit separator must be surrounded by
digits. Can only be modified with [`feature`][crate#features] `format`.
Defaults to [`false`].

# Examples

Using a digit separator of `_`.

| Input | Valid? |
|:-:|:-:|
| `1.1` | ✔️ |
| `1._` | ❌ |
| `1.1_1` | ✔️ |
| `1.1_` | ❌ |
| `1._1` | ❌ |

# Used For

- Parse Float

```rust
fn get_fraction_internal_digit_separator(self: &Self) -> bool
```



## lexical_util::format_builder::NumberFormatBuilder::get_fraction_leading_digit_separator

*Function*

Get if a digit separator is allowed before any fraction digits.

This will consider an input of only the digit separator
to be a identical to empty input. Can only be modified with
[`feature`][crate#features] `format`. Defaults to [`false`].

# Examples

Using a digit separator of `_`.

| Input | Valid? |
|:-:|:-:|
| `1.1` | ✔️ |
| `1._` | ❌ |
| `1.1_1` | ❌ |
| `1.1_` | ❌ |
| `1._1` | ✔️ |

# Used For

- Parse Float

```rust
fn get_fraction_leading_digit_separator(self: &Self) -> bool
```



## lexical_util::format_builder::NumberFormatBuilder::get_fraction_trailing_digit_separator

*Function*

Get if a digit separator is allowed after any fraction digits.

This will consider an input of only the digit separator
to be a identical to empty input. Can only be modified with
[`feature`][crate#features] `format`. Defaults to [`false`]. # Examples

Using a digit separator of `_`.

| Input | Valid? |
|:-:|:-:|
| `1.1` | ✔️ |
| `1._` | ❌ |
| `1.1_1` | ❌ |
| `1.1_` | ✔️ |
| `1._1` | ❌ |

# Used For

- Parse Float

```rust
fn get_fraction_trailing_digit_separator(self: &Self) -> bool
```



## lexical_util::format_builder::NumberFormatBuilder::get_integer_consecutive_digit_separator

*Function*

Get if multiple consecutive integer digit separators are allowed.

That is, using `_` as a digit separator `__` would be allowed where any
digit separators (leading, trailing, internal) are allowed in the
integer. Can only be modified with [`feature`][crate#features] `format`.
Defaults to [`false`].

# Used For

- Parse Float
- Parse Integer

```rust
fn get_integer_consecutive_digit_separator(self: &Self) -> bool
```



## lexical_util::format_builder::NumberFormatBuilder::get_integer_internal_digit_separator

*Function*

Get if digit separators are allowed between integer digits.

This will not consider an input of only the digit separator
to be a valid separator: the digit separator must be surrounded by
digits. Can only be modified with [`feature`][crate#features] `format`.
Defaults to [`false`].

# Examples

Using a digit separator of `_`.

| Input | Valid? |
|:-:|:-:|
| `1` | ✔️ |
| `_` | ❌ |
| `1_1` | ✔️ |
| `1_` | ❌ |
| `_1` | ❌ |

# Used For

- Parse Float
- Parse Integer

```rust
fn get_integer_internal_digit_separator(self: &Self) -> bool
```



## lexical_util::format_builder::NumberFormatBuilder::get_integer_leading_digit_separator

*Function*

Get if a digit separator is allowed before any integer digits.

This will consider an input of only the digit separator
to be a identical to empty input. Can only be modified with
[`feature`][crate#features] `format`. Defaults to [`false`].

# Examples

Using a digit separator of `_`.

| Input | Valid? |
|:-:|:-:|
| `1` | ✔️ |
| `_` | ❌ |
| `1_1` | ❌ |
| `1_` | ❌ |
| `_1` | ✔️ |

# Used For

- Parse Float
- Parse Integer

```rust
fn get_integer_leading_digit_separator(self: &Self) -> bool
```



## lexical_util::format_builder::NumberFormatBuilder::get_integer_trailing_digit_separator

*Function*

Get if a digit separator is allowed after any integer digits.

This will consider an input of only the digit separator
to be a identical to empty input. Can only be modified with
[`feature`][crate#features] `format`. Defaults to [`false`].

# Examples

Using a digit separator of `_`.

| Input | Valid? |
|:-:|:-:|
| `1` | ✔️ |
| `_` | ❌ |
| `1_1` | ❌ |
| `1_` | ✔️ |
| `_1` | ❌ |

# Used For

- Parse Float
- Parse Integer

```rust
fn get_integer_trailing_digit_separator(self: &Self) -> bool
```



## lexical_util::format_builder::NumberFormatBuilder::get_mantissa_radix

*Function*

Get the radix for mantissa digits.

This is only used for the significant digits, that is, the integral and
fractional components. Can only be modified with
[`feature`][crate#features] `power-of-two` or `radix`. Defaults
to `10`.

| Radix | String | Number |
|:-:|:-:|:-:|
| 2 | "10011010010" | 1234 |
| 3 | "1200201" | 1234 |
| 8 | "2322" | 1234 |
| 10 | "1234" | 1234 |
| 16 | "4d2" | 1234 |
| 31 | "18p" | 1234 |

# Used For

- Parse Float
- Parse Integer
- Write Float
- Write Integer

```rust
fn get_mantissa_radix(self: &Self) -> u8
```



## lexical_util::format_builder::NumberFormatBuilder::get_no_exponent_notation

*Function*

Get if exponent notation is not allowed.

Can only be modified with [`feature`][crate#features] `format`. Defaults
to `false`.

# Examples

| Input | Valid? |
|:-:|:-:|
| `1` | ✔️ |
| `1.1` | ✔️ |
| `1.1e` | ❌ |
| `1.1e5` | ❌ |

# Used For

- Parse Float
- Write Float

```rust
fn get_no_exponent_notation(self: &Self) -> bool
```



## lexical_util::format_builder::NumberFormatBuilder::get_no_exponent_without_fraction

*Function*

Get if an exponent without fraction is not allowed.

Can only be modified with [`feature`][crate#features] `format`. Defaults
to `false`.

# Examples

| Input | Valid? |
|:-:|:-:|
| `1e3` | ❌ |
| `1.e3` | ❌ |
| `1.1e` | ✔️ |
| `.1e3` | ✔️ |

# Used For

- Parse Float

```rust
fn get_no_exponent_without_fraction(self: &Self) -> bool
```



## lexical_util::format_builder::NumberFormatBuilder::get_no_float_leading_zeros

*Function*

Get if leading zeros before a float are not allowed.

This is before the significant digits of the float, that is, if there is
1 or more digits in the integral component and the leading digit is 0,
Can only be modified with [`feature`][crate#features] `format`. Defaults
to [`false`].

# Examples

| Input | Valid? |
|:-:|:-:|
| `01` | ❌ |
| `01.0` | ❌ |
| `0` | ✔️ |
| `10` | ✔️ |
| `0.1` | ✔️ |

# Used For

- Parse Float

```rust
fn get_no_float_leading_zeros(self: &Self) -> bool
```



## lexical_util::format_builder::NumberFormatBuilder::get_no_integer_leading_zeros

*Function*

Get if leading zeros before an integer are not allowed.

Can only be modified with [`feature`][crate#features] `format`. Defaults
to [`false`].

# Examples

| Input | Valid? |
|:-:|:-:|
| `01` | ❌ |
| `0` | ✔️ |
| `10` | ✔️ |

# Used For

- Parse Integer

```rust
fn get_no_integer_leading_zeros(self: &Self) -> bool
```



## lexical_util::format_builder::NumberFormatBuilder::get_no_positive_exponent_sign

*Function*

Get if a positive sign before the exponent is not allowed.

Can only be modified with [`feature`][crate#features] `format`. Defaults
to `false`.

# Examples

| Input | Valid? |
|:-:|:-:|
| `1.1e3` | ✔️ |
| `1.1e-3` | ✔️ |
| `1.1e+3` | ❌ |

# Used For

- Parse Float
- Write Float

```rust
fn get_no_positive_exponent_sign(self: &Self) -> bool
```



## lexical_util::format_builder::NumberFormatBuilder::get_no_positive_mantissa_sign

*Function*

Get if a positive sign before the mantissa is not allowed.

Can only be modified with [`feature`][crate#features] `format`. Defaults
to `false`.

# Examples

| Input | Valid? |
|:-:|:-:|
| `1.1` | ✔️ |
| `-1.1` | ✔️ |
| `+1.1` | ❌ |

# Used For

- Parse Float
- Parse Integer
- Write Float

```rust
fn get_no_positive_mantissa_sign(self: &Self) -> bool
```



## lexical_util::format_builder::NumberFormatBuilder::get_no_special

*Function*

Get if special (non-finite) values are not allowed.

Can only be modified with [`feature`][crate#features] `format`. Defaults
to `false`.

# Examples

| Input | Valid? |
|:-:|:-:|
| `NaN` | ❌ |
| `inf` | ❌ |
| `-Infinity` | ❌ |
| `1.1e` | ✔️ |

# Used For

- Parse Float

```rust
fn get_no_special(self: &Self) -> bool
```



## lexical_util::format_builder::NumberFormatBuilder::get_required_exponent_digits

*Function*

Get if digits are required after the exponent character, if the exponent
is present.

Can only be modified with [`feature`][crate#features] `format`. Defaults
to [`true`].

# Examples

| Input | Valid? |
|:-:|:-:|
| `1.1e+3` | ✔️ |
| `1.1e3` | ✔️ |
| `1.1e+` | ❌ |
| `1.1e` | ❌ |

# Used For

- Parse Float

```rust
fn get_required_exponent_digits(self: &Self) -> bool
```



## lexical_util::format_builder::NumberFormatBuilder::get_required_exponent_notation

*Function*

Get if exponent notation is required.

Can only be modified with [`feature`][crate#features] `format`. Defaults
to [`false`].

# Examples

| Input | Valid? |
|:-:|:-:|
| `1` | ❌ |
| `1.0` | ❌ |
| `1e3` | ✔️ |
| `1.1e3` | ✔️ |

# Used For

- Parse Float
- Write Float

```rust
fn get_required_exponent_notation(self: &Self) -> bool
```



## lexical_util::format_builder::NumberFormatBuilder::get_required_exponent_sign

*Function*

Get if a sign symbol before the exponent is required.

Can only be modified with [`feature`][crate#features] `format`. Defaults
to `false`.

# Examples

| Input | Valid? |
|:-:|:-:|
| `1.1e3` | ❌ |
| `1.1e-3` | ✔️ |
| `1.1e+3` | ✔️ |

# Used For

- Parse Float
- Write Float

```rust
fn get_required_exponent_sign(self: &Self) -> bool
```



## lexical_util::format_builder::NumberFormatBuilder::get_required_fraction_digits

*Function*

Get if digits are required after the decimal point, if the decimal point
is present.

Can only be modified with [`feature`][crate#features] `format`. Defaults
to [`false`].

# Examples

| Input | Valid? |
|:-:|:-:|
| `1.1` | ✔️ |
| `1` | ✔️ |
| `1.` | ❌ |

# Used For

- Parse Float

```rust
fn get_required_fraction_digits(self: &Self) -> bool
```



## lexical_util::format_builder::NumberFormatBuilder::get_required_integer_digits

*Function*

Get if digits are required before the decimal point.

Can only be modified with [`feature`][crate#features] `format`. Defaults
to [`false`].

# Examples

| Input | Valid? |
|:-:|:-:|
| `1.1` | ✔️ |
| `0.1` | ✔️ |
| `1` | ✔️ |
| `.1` | ❌ |

# Used For

- Parse Float

```rust
fn get_required_integer_digits(self: &Self) -> bool
```



## lexical_util::format_builder::NumberFormatBuilder::get_required_mantissa_digits

*Function*

Get if at least 1 significant digit is required.

If not required, then values like `.` (`0`) are valid, but empty strings
are still invalid. Can only be modified with [`feature`][crate#features]
`format`. Defaults to [`true`].

# Examples

| Input | Valid? |
|:-:|:-:|
| `1.1` | ✔️ |
| `.` | ✔️ |
| `e10` | ✔️ |
| `.e10` | ✔️ |
|  | ❌ |

# Used For

- Parse Float

```rust
fn get_required_mantissa_digits(self: &Self) -> bool
```



## lexical_util::format_builder::NumberFormatBuilder::get_required_mantissa_sign

*Function*

Get if a sign symbol before the mantissa is required.

Can only be modified with [`feature`][crate#features] `format`. Defaults
to `false`.

# Examples

| Input | Valid? |
|:-:|:-:|
| `1.1` | ❌ |
| `-1.1` | ✔️ |
| `+1.1` | ✔️ |

# Used For

- Parse Float
- Parse Integer
- Write Float

```rust
fn get_required_mantissa_sign(self: &Self) -> bool
```



## lexical_util::format_builder::NumberFormatBuilder::get_special_digit_separator

*Function*

Get if any digit separators are allowed in special (non-finite) values.

This enables leading, trailing, internal, and consecutive digit
separators for any special floats: for example, `N__a_N_` is considered
the same as `NaN`. Can only be modified with [`feature`][crate#features]
`format`. Defaults to [`false`].

# Used For

- Parse Float

```rust
fn get_special_digit_separator(self: &Self) -> bool
```



## lexical_util::format_builder::NumberFormatBuilder::integer_consecutive_digit_separator

*Function*

Set if multiple consecutive integer digit separators are allowed.

That is, using `_` as a digit separator `__` would be allowed where any
digit separators (leading, trailing, internal) are allowed in the
integer. Defaults to [`false`].

# Examples

Using a digit separator of `_` with only internal integer digit
separators being valid.

| Input | Valid? |
|:-:|:-:|
| `1` | ✔️ |
| `_` | ❌ |
| `1_1` | ✔️ |
| `1__1` | ✔️ |
| `1_` | ❌ |
| `_1` | ❌ |

# Used For

- Parse Float
- Parse Integer

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .digit_separator(num::NonZeroU8::new(b'_'))
    .integer_internal_digit_separator(true)
    .integer_consecutive_digit_separator(true)
    .build_strict();
assert_eq!(parse_with_options::<f64, FORMAT>(b"1", &PF_OPTS), Ok(1.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"_", &PF_OPTS), Err(Error::InvalidDigit(0)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1_1", &PF_OPTS), Ok(11.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1__1", &PF_OPTS), Ok(11.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1_", &PF_OPTS), Err(Error::InvalidDigit(1)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"_1", &PF_OPTS), Err(Error::InvalidDigit(0)));

assert_eq!(parse_with_options::<i64, FORMAT>(b"1", &PI_OPTS), Ok(1));
assert_eq!(parse_with_options::<i64, FORMAT>(b"_", &PI_OPTS), Err(Error::InvalidDigit(0)));
assert_eq!(parse_with_options::<i64, FORMAT>(b"1_1", &PI_OPTS), Ok(11));
assert_eq!(parse_with_options::<i64, FORMAT>(b"1__1", &PI_OPTS), Ok(11));
assert_eq!(parse_with_options::<i64, FORMAT>(b"1_", &PI_OPTS), Err(Error::InvalidDigit(1)));
assert_eq!(parse_with_options::<i64, FORMAT>(b"_1", &PI_OPTS), Err(Error::InvalidDigit(0)));
```
-->

```rust
fn integer_consecutive_digit_separator(self: Self, flag: bool) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::integer_internal_digit_separator

*Function*

Set if digit separators are allowed between integer digits.

This will not consider an input of only the digit separator
to be a valid separator: the digit separator must be surrounded by
digits. Defaults to [`false`].

# Examples

Using a digit separator of `_`.

| Input | Valid? |
|:-:|:-:|
| `1` | ✔️ |
| `_` | ❌ |
| `1_1` | ✔️ |
| `1_` | ❌ |
| `_1` | ❌ |

# Used For

- Parse Float
- Parse Integer

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .digit_separator(num::NonZeroU8::new(b'_'))
    .integer_internal_digit_separator(true)
    .build_strict();
assert_eq!(parse_with_options::<f64, FORMAT>(b"1", &PF_OPTS), Ok(1.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"_", &PF_OPTS), Err(Error::InvalidDigit(0)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1_1", &PF_OPTS), Ok(11.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1_", &PF_OPTS), Err(Error::InvalidDigit(1)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"_1", &PF_OPTS), Err(Error::InvalidDigit(0)));

assert_eq!(parse_with_options::<i64, FORMAT>(b"1", &PI_OPTS), Ok(1));
assert_eq!(parse_with_options::<i64, FORMAT>(b"_", &PI_OPTS), Err(Error::InvalidDigit(0)));
assert_eq!(parse_with_options::<i64, FORMAT>(b"1_1", &PI_OPTS), Ok(11));
assert_eq!(parse_with_options::<i64, FORMAT>(b"1_", &PI_OPTS), Err(Error::InvalidDigit(1)));
assert_eq!(parse_with_options::<i64, FORMAT>(b"_1", &PI_OPTS), Err(Error::InvalidDigit(0)));
```
-->

```rust
fn integer_internal_digit_separator(self: Self, flag: bool) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::integer_leading_digit_separator

*Function*

Set if a digit separator is allowed before any integer digits.

This will consider an input of only the digit separator
to be a identical to empty input. Defaults to [`false`].

# Examples

Using a digit separator of `_`.

| Input | Valid? |
|:-:|:-:|
| `1` | ✔️ |
| `_` | ❌ |
| `1_1` | ❌ |
| `1_` | ❌ |
| `_1` | ✔️ |

# Used For

- Parse Float
- Parse Integer

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .digit_separator(num::NonZeroU8::new(b'_'))
    .integer_leading_digit_separator(true)
    .build_strict();
assert_eq!(parse_with_options::<f64, FORMAT>(b"1", &PF_OPTS), Ok(1.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"_", &PF_OPTS), Err(Error::Empty(1)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1_1", &PF_OPTS), Err(Error::InvalidDigit(1)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1_", &PF_OPTS), Err(Error::InvalidDigit(1)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"_1", &PF_OPTS), Ok(1.0));

assert_eq!(parse_with_options::<i64, FORMAT>(b"1", &PI_OPTS), Ok(1));
assert_eq!(parse_with_options::<i64, FORMAT>(b"_", &PI_OPTS), Err(Error::Empty(1)));
assert_eq!(parse_with_options::<i64, FORMAT>(b"1_1", &PI_OPTS), Err(Error::InvalidDigit(1)));
assert_eq!(parse_with_options::<i64, FORMAT>(b"1_", &PI_OPTS), Err(Error::InvalidDigit(1)));
assert_eq!(parse_with_options::<i64, FORMAT>(b"_1", &PI_OPTS), Ok(1));
```
-->

```rust
fn integer_leading_digit_separator(self: Self, flag: bool) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::integer_trailing_digit_separator

*Function*

Set if a digit separator is allowed after any integer digits.

This will consider an input of only the digit separator
to be a identical to empty input. Defaults to [`false`].

# Examples

Using a digit separator of `_`.

| Input | Valid? |
|:-:|:-:|
| `1` | ✔️ |
| `_` | ❌ |
| `1_1` | ❌ |
| `1_` | ✔️ |
| `_1` | ❌ |

# Used For

- Parse Float
- Parse Integer

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .digit_separator(num::NonZeroU8::new(b'_'))
    .integer_trailing_digit_separator(true)
    .build_strict();
assert_eq!(parse_with_options::<f64, FORMAT>(b"1", &PF_OPTS), Ok(1.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"_", &PF_OPTS), Err(Error::Empty(1)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1_1", &PF_OPTS), Err(Error::InvalidDigit(1)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1_", &PF_OPTS), Ok(1.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"_1", &PF_OPTS), Err(Error::InvalidDigit(0)));

assert_eq!(parse_with_options::<i64, FORMAT>(b"1", &PI_OPTS), Ok(1));
assert_eq!(parse_with_options::<i64, FORMAT>(b"_", &PI_OPTS), Err(Error::Empty(1)));
assert_eq!(parse_with_options::<i64, FORMAT>(b"1_1", &PI_OPTS), Err(Error::InvalidDigit(1)));
assert_eq!(parse_with_options::<i64, FORMAT>(b"1_", &PI_OPTS), Ok(1));
assert_eq!(parse_with_options::<i64, FORMAT>(b"_1", &PI_OPTS), Err(Error::InvalidDigit(0)));
```
-->

```rust
fn integer_trailing_digit_separator(self: Self, flag: bool) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::mantissa_radix

*Function*

Set the radix for mantissa digits.

This is only used for the significant digits, that is, the integral and
fractional components. Defaults to `10`.

| Radix | String | Number |
|:-:|:-:|:-:|
| 2 | "10011010010" | 1234 |
| 3 | "1200201" | 1234 |
| 8 | "2322" | 1234 |
| 10 | "1234" | 1234 |
| 16 | "4d2" | 1234 |
| 31 | "18p" | 1234 |

# Used For

- Parse Float
- Parse Integer
- Write Float
- Write Integer

<!-- TEST
```rust
const BASE2: u128 = NumberFormatBuilder::from_radix(2);
const BASE3: u128 = NumberFormatBuilder::from_radix(3);
const BASE8: u128 = NumberFormatBuilder::from_radix(8);
const BASE10: u128 = NumberFormatBuilder::from_radix(10);
const BASE16: u128 = NumberFormatBuilder::from_radix(16);
const BASE31: u128 = NumberFormatBuilder::from_radix(31);
const PI_RDX: ParseIntegerOptions = ParseIntegerOptions::from_radix(16);
const PF_RDX: ParseFloatOptions = ParseFloatOptions::from_radix(16);
const WI_RDX: WriteIntegerOptions = WriteIntegerOptions::from_radix(16);
const WF_RDX: WriteFloatOptions = WriteFloatOptions::from_radix(16);

assert_eq!(parse_with_options::<f64, BASE2>(b"10011010010", &PF_RDX), Ok(1234.0));
assert_eq!(parse_with_options::<f64, BASE3>(b"1200201", &PF_RDX), Ok(1234.0));
assert_eq!(parse_with_options::<f64, BASE8>(b"2322", &PF_RDX), Ok(1234.0));
assert_eq!(parse_with_options::<f64, BASE10>(b"1234", &PF_RDX), Ok(1234.0));
assert_eq!(parse_with_options::<f64, BASE16>(b"4d2", &PF_RDX), Ok(1234.0));
assert_eq!(parse_with_options::<f64, BASE31>(b"18p", &PF_RDX), Ok(1234.0));

assert_eq!(parse_with_options::<i64, BASE2>(b"10011010010", &PI_RDX), Ok(1234));
assert_eq!(parse_with_options::<i64, BASE3>(b"1200201", &PI_RDX), Ok(1234));
assert_eq!(parse_with_options::<i64, BASE8>(b"2322", &PI_RDX), Ok(1234));
assert_eq!(parse_with_options::<i64, BASE10>(b"1234", &PI_RDX), Ok(1234));
assert_eq!(parse_with_options::<i64, BASE16>(b"4d2", &PI_RDX), Ok(1234));
assert_eq!(parse_with_options::<i64, BASE31>(b"18p", &PI_RDX), Ok(1234));

let mut buffer = [0u8; BUFFER_SIZE];
assert_eq!(write_with_options::<f64, BASE2>(1234.0, &mut buffer, &WF_RDX), b"1.001101001^1010");
assert_eq!(write_with_options::<f64, BASE3>(1234.0, &mut buffer, &WF_RDX), b"1200201.0");
assert_eq!(write_with_options::<f64, BASE8>(1234.0, &mut buffer, &WF_RDX), b"2.322^3");
assert_eq!(write_with_options::<f64, BASE10>(1234.0, &mut buffer, &WF_RDX), b"1234.0");
assert_eq!(write_with_options::<f64, BASE16>(1234.0, &mut buffer, &WF_RDX), b"4.D2^2");
assert_eq!(write_with_options::<f64, BASE31>(1234.0, &mut buffer, &WF_RDX), b"18P.0");

assert_eq!(write_with_options::<i64, BASE2>(1234, &mut buffer, &WI_RDX), b"10011010010");
assert_eq!(write_with_options::<i64, BASE3>(1234, &mut buffer, &WI_RDX), b"1200201");
assert_eq!(write_with_options::<i64, BASE8>(1234, &mut buffer, &WI_RDX), b"2322");
assert_eq!(write_with_options::<i64, BASE10>(1234, &mut buffer, &WI_RDX), b"1234");
assert_eq!(write_with_options::<i64, BASE16>(1234, &mut buffer, &WI_RDX), b"4D2");
assert_eq!(write_with_options::<i64, BASE31>(1234, &mut buffer, &WI_RDX), b"18P");
```
-->

```rust
fn mantissa_radix(self: Self, radix: u8) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::no_exponent_notation

*Function*

Set if exponent notation is not allowed.

Defaults to `false`.

# Examples

| Input | Valid? |
|:-:|:-:|
| `1` | ✔️ |
| `1.1` | ✔️ |
| `1.1e` | ❌ |
| `1.1e5` | ❌ |

# Used For

- Parse Float
- Write Float

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .no_exponent_notation(true)
    .build_strict();
assert_eq!(parse_with_options::<f64, FORMAT>(b"1", &PF_OPTS), Ok(1.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1", &PF_OPTS), Ok(1.1));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e", &PF_OPTS), Err(Error::InvalidExponent(3)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e5", &PF_OPTS), Err(Error::InvalidExponent(3)));

const SIZE: usize = WF_OPTS.buffer_size_const::<f64, FORMAT>();
let mut buffer = [0u8; SIZE];
assert_eq!(write(1.0e10, &mut buffer), b"1.0e10");
assert_eq!(write_with_options::<f64, FORMAT>(1.0, &mut buffer, &WF_OPTS), b"1.0");
assert_eq!(write_with_options::<f64, FORMAT>(1.1, &mut buffer, &WF_OPTS), b"1.1");
assert_eq!(write_with_options::<f64, FORMAT>(1.0e10, &mut buffer, &WF_OPTS), b"10000000000.0");
```
-->

```rust
fn no_exponent_notation(self: Self, flag: bool) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::no_exponent_without_fraction

*Function*

Set if an exponent without fraction is not allowed.

Defaults to `false`.

# Examples

| Input | Valid? |
|:-:|:-:|
| `1e3` | ❌ |
| `1.e3` | ✔️ |
| `1.1e` | ✔️ |
| `.1e3` | ✔️ |

# Used For

- Parse Float

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .no_exponent_without_fraction(true)
    .build_strict();
assert_eq!(parse_with_options::<f64, FORMAT>(b"1e3", &PF_OPTS), Err(Error::ExponentWithoutFraction(1)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.e3", &PF_OPTS), Ok(1000.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1", &PF_OPTS), Ok(1.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e3", &PF_OPTS), Ok(1.1e3));
assert_eq!(parse_with_options::<f64, FORMAT>(b".1e3", &PF_OPTS), Ok(1.0e2));
```
-->

```rust
fn no_exponent_without_fraction(self: Self, flag: bool) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::no_float_leading_zeros

*Function*

Set if leading zeros before a float are not allowed.

This is before the significant digits of the float, that is, if there is
1 or more digits in the integral component and the leading digit is 0,
Defaults to [`false`].

# Examples

| Input | Valid? |
|:-:|:-:|
| `01` | ❌ |
| `01.0` | ❌ |
| `0` | ✔️ |
| `10` | ✔️ |
| `0.1` | ✔️ |

# Used For

- Parse Float

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .no_float_leading_zeros(true)
    .build_strict();
assert_eq!(parse::<f64>(b"01"), Ok(1.0));
assert_eq!(parse::<f64>(b"+01"), Ok(1.0));
assert_eq!(parse::<f64>(b"0"), Ok(0.0));
assert_eq!(parse::<f64>(b"10"), Ok(10.0));
assert_eq!(parse::<f64>(b"0.1"), Ok(0.1));

assert_eq!(parse_with_options::<f64, FORMAT>(b"01", &PF_OPTS), Err(Error::InvalidLeadingZeros(0)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"+01", &PF_OPTS), Err(Error::InvalidLeadingZeros(1)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"0", &PF_OPTS), Ok(0.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"10", &PF_OPTS), Ok(10.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"0.1", &PF_OPTS), Ok(0.1));
```
-->

```rust
fn no_float_leading_zeros(self: Self, flag: bool) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::no_integer_leading_zeros

*Function*

Set if leading zeros before an integer are not allowed.

Defaults to [`false`].

# Examples

| Input | Valid? |
|:-:|:-:|
| `01` | ❌ |
| `0` | ✔️ |
| `10` | ✔️ |

# Used For

- Parse Integer

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .no_integer_leading_zeros(true)
    .build_strict();
assert_eq!(parse::<i64>(b"01"), Ok(1));
assert_eq!(parse::<i64>(b"+01"), Ok(1));
assert_eq!(parse::<i64>(b"0"), Ok(0));
assert_eq!(parse::<i64>(b"10"), Ok(10));

assert_eq!(parse_with_options::<i64, FORMAT>(b"01", &PI_OPTS), Err(Error::InvalidLeadingZeros(0)));
assert_eq!(parse_with_options::<i64, FORMAT>(b"+01", &PI_OPTS), Err(Error::InvalidLeadingZeros(1)));
assert_eq!(parse_with_options::<i64, FORMAT>(b"0", &PI_OPTS), Ok(0));
assert_eq!(parse_with_options::<i64, FORMAT>(b"10", &PI_OPTS), Ok(10));
```
-->

```rust
fn no_integer_leading_zeros(self: Self, flag: bool) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::no_positive_exponent_sign

*Function*

Set if a positive sign before the exponent is not allowed.

Defaults to `false`.

# Examples

| Input | Valid? |
|:-:|:-:|
| `1.1e3` | ✔️ |
| `1.1e-3` | ✔️ |
| `1.1e+3` | ❌ |

# Used For

- Parse Float
- Write Float

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .no_positive_exponent_sign(true)
    .build_strict();
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e15", &PF_OPTS), Ok(1.1e15));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e+15", &PF_OPTS), Err(Error::InvalidPositiveExponentSign(4)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e-15", &PF_OPTS), Ok(1.1e-15));

let mut buffer = [0u8; BUFFER_SIZE];
assert_eq!(write_with_options::<f64, FORMAT>(1.1e15, &mut buffer, &WF_OPTS), b"1.1e15");
assert_eq!(write_with_options::<f64, FORMAT>(1.1e-15, &mut buffer, &WF_OPTS), b"1.1e-15");
```
-->

```rust
fn no_positive_exponent_sign(self: Self, flag: bool) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::no_positive_mantissa_sign

*Function*

Set if a positive sign before the mantissa is not allowed.

Defaults to `false`.

# Examples

| Input | Valid? |
|:-:|:-:|
| `1.1` | ✔️ |
| `-1.1` | ✔️ |
| `+1.1` | ❌ |

# Used For

- Parse Float
- Parse Integer
- Write Float

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .no_positive_mantissa_sign(true)
    .build_strict();
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1", &PF_OPTS), Ok(1.1));
assert_eq!(parse_with_options::<f64, FORMAT>(b"-1.1", &PF_OPTS), Ok(-1.1));
assert_eq!(parse_with_options::<f64, FORMAT>(b"+1.1", &PF_OPTS), Err(Error::InvalidPositiveSign(0)));

let mut buffer = [0u8; BUFFER_SIZE];
assert_eq!(write_with_options::<f64, FORMAT>(1.1, &mut buffer, &WF_OPTS), b"1.1");
assert_eq!(write_with_options::<f64, FORMAT>(-1.1, &mut buffer, &WF_OPTS), b"-1.1");
```
-->

```rust
fn no_positive_mantissa_sign(self: Self, flag: bool) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::no_special

*Function*

Set if special (non-finite) values are not allowed.

Defaults to `false`.

# Examples

| Input | Valid? |
|:-:|:-:|
| `NaN` | ❌ |
| `inf` | ❌ |
| `-Infinity` | ❌ |
| `1.1e3` | ✔️ |

# Used For

- Parse Float

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .no_special(true)
    .build_strict();
assert_eq!(parse::<f64>(b"NaN").map(|x| x.is_nan()), Ok(true));
assert_eq!(parse::<f64>(b"inf"), Ok(f64::INFINITY));
assert_eq!(parse::<f64>(b"infinity"), Ok(f64::INFINITY));
assert_eq!(parse::<f64>(b"1.1e3"), Ok(1.1e3));

assert_eq!(parse_with_options::<f64, FORMAT>(b"NaN", &PF_OPTS), Err(Error::InvalidDigit(0)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"inf", &PF_OPTS), Err(Error::InvalidDigit(0)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"infinity", &PF_OPTS), Err(Error::InvalidDigit(0)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e3", &PF_OPTS), Ok(1.1e3));
```
-->

```rust
fn no_special(self: Self, flag: bool) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::required_exponent_digits

*Function*

Set if digits are required after the exponent character, if the exponent
is present.

Defaults to [`true`].

# Examples

| Input | Valid? |
|:-:|:-:|
| `1.1e+3` | ✔️ |
| `1.1e3` | ✔️ |
| `1.1e+` | ❌ |
| `1.1e` | ❌ |

# Used For

- Parse Float

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .required_fraction_digits(true)
    .build_strict();
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e+3", &PF_OPTS), Ok(1.1e3));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e3", &PF_OPTS), Ok(1.1e3));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e+", &PF_OPTS), Err(Error::EmptyExponent(5)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e", &PF_OPTS), Err(Error::EmptyExponent(4)));
```
-->

```rust
fn required_exponent_digits(self: Self, flag: bool) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::required_exponent_notation

*Function*

Set if exponent notation is required.

Defaults to [`false`].

# Examples

| Input | Valid? |
|:-:|:-:|
| `1` | ❌ |
| `1.0` | ❌ |
| `1e3` | ✔️ |
| `1.1e3` | ✔️ |

# Used For

- Parse Float
- Write Float

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .required_exponent_notation(true)
    .build_strict();
assert_eq!(parse_with_options::<f64, FORMAT>(b"1", &PF_OPTS), Err(Error::MissingExponent(1)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.0", &PF_OPTS), Err(Error::MissingExponent(3)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.0e3", &PF_OPTS), Ok(1.0e3));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e3", &PF_OPTS), Ok(1.1e3));

const SIZE: usize = WF_OPTS.buffer_size_const::<f64, FORMAT>();
let mut buffer = [0u8; SIZE];
assert_eq!(write_with_options::<f64, FORMAT>(1.0, &mut buffer, &WF_OPTS), b"1.0e0");
assert_eq!(write_with_options::<f64, FORMAT>(1.1, &mut buffer, &WF_OPTS), b"1.1e0");
assert_eq!(write_with_options::<f64, FORMAT>(1.0e3, &mut buffer, &WF_OPTS), b"1.0e3");
assert_eq!(write_with_options::<f64, FORMAT>(1.1e3, &mut buffer, &WF_OPTS), b"1.1e3");
```
-->

```rust
fn required_exponent_notation(self: Self, flag: bool) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::required_exponent_sign

*Function*

Set if a sign symbol before the exponent is required.

Defaults to `false`.

# Examples

| Input | Valid? |
|:-:|:-:|
| `1.1e3` | ❌ |
| `1.1e-3` | ✔️ |
| `1.1e+3` | ✔️ |

# Used For

- Parse Float
- Write Float

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .required_exponent_sign(true)
    .build_strict();
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e15", &PF_OPTS), Err(Error::MissingExponentSign(4)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e+15", &PF_OPTS), Ok(1.1e15));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1e-15", &PF_OPTS), Ok(1.1e-15));

let mut buffer = [0u8; BUFFER_SIZE];
assert_eq!(write_with_options::<f64, FORMAT>(1.1e15, &mut buffer, &WF_OPTS), b"1.1e+15");
assert_eq!(write_with_options::<f64, FORMAT>(1.1e-15, &mut buffer, &WF_OPTS), b"1.1e-15");
```
-->

```rust
fn required_exponent_sign(self: Self, flag: bool) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::required_fraction_digits

*Function*

Set if digits are required after the decimal point, if the decimal point
is present.

Defaults to [`false`].

# Examples

| Input | Valid? |
|:-:|:-:|
| `1.1` | ✔️ |
| `0.1` | ✔️ |
| `1` | ✔️ |
| `.1` | ✔️ |
| `1.` | ❌ |
| | ❌ |

# Used For

- Parse Float

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .required_fraction_digits(true)
    .build_strict();
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1", &PF_OPTS), Ok(1.1));
assert_eq!(parse_with_options::<f64, FORMAT>(b"0.1", &PF_OPTS), Ok(0.1));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1", &PF_OPTS), Ok(1.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.", &PF_OPTS), Err(Error::EmptyFraction(2)));
assert_eq!(parse_with_options::<f64, FORMAT>(b".1", &PF_OPTS), Ok(0.1));
```
-->

```rust
fn required_fraction_digits(self: Self, flag: bool) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::required_integer_digits

*Function*

Set if digits are required before the decimal point.

Defaults to [`false`].

# Examples

| Input | Valid? |
|:-:|:-:|
| `1.1` | ✔️ |
| `0.1` | ✔️ |
| `1` | ✔️ |
| `.1` | ❌ |
| `1.` | ❌ |
|  | ❌ |

 # Used For

- Parse Float

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .required_integer_digits(true)
    .build_strict();
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1", &PF_OPTS), Ok(1.1));
assert_eq!(parse_with_options::<f64, FORMAT>(b"0.1", &PF_OPTS), Ok(0.1));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1", &PF_OPTS), Ok(1.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.", &PF_OPTS), Ok(1.0));
assert_eq!(parse_with_options::<f64, FORMAT>(b".1", &PF_OPTS), Err(Error::EmptyInteger(0)));
```
-->

```rust
fn required_integer_digits(self: Self, flag: bool) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::required_mantissa_digits

*Function*

Set if at least 1 significant digit is required.

If not required, then values like `.` (`0`) are valid, but empty strings
are still invalid. Defaults to [`true`].

# Examples

| Input | Valid? |
|:-:|:-:|
| `1.1` | ✔️ |
| `.` | ✔️ |
| `e10` | ❌ |
| `.e10` | ❌ |
| | ❌ |

# Used For

- Parse Float

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .required_mantissa_digits(true)
    .build_strict();
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1", &PF_OPTS), Ok(1.1));
assert_eq!(parse_with_options::<f64, FORMAT>(b".", &PF_OPTS), Err(Error::EmptyMantissa(1)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"e10", &PF_OPTS), Err(Error::EmptyMantissa(0)));
assert_eq!(parse_with_options::<f64, FORMAT>(b".e10", &PF_OPTS), Err(Error::EmptyMantissa(1)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"", &PF_OPTS), Err(Error::Empty(0)));
```
-->

```rust
fn required_mantissa_digits(self: Self, flag: bool) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::required_mantissa_sign

*Function*

Set if a sign symbol before the mantissa is required.

Defaults to `false`.

# Examples

| Input | Valid? |
|:-:|:-:|
| `1.1` | ❌ |
| `-1.1` | ✔️ |
| `+1.1` | ✔️ |

# Used For

- Parse Float
- Parse Integer
- Write Float
- Write Integer

<!-- TEST
```rust
const FORMAT: u128 = NumberFormatBuilder::new()
    .required_mantissa_sign(true)
    .build_strict();
assert_eq!(parse_with_options::<f64, FORMAT>(b"1.1", &PF_OPTS), Err(Error::MissingSign(0)));
assert_eq!(parse_with_options::<f64, FORMAT>(b"+1.1", &PF_OPTS), Ok(1.1));
assert_eq!(parse_with_options::<f64, FORMAT>(b"-1.1", &PF_OPTS), Ok(-1.1));

assert_eq!(parse_with_options::<i64, FORMAT>(b"1", &PI_OPTS), Err(Error::MissingSign(0)));
assert_eq!(parse_with_options::<i64, FORMAT>(b"+1", &PI_OPTS), Ok(1));
assert_eq!(parse_with_options::<i64, FORMAT>(b"-1", &PI_OPTS), Ok(-1));

let mut buffer = [0u8; BUFFER_SIZE];
assert_eq!(write_with_options::<f64, FORMAT>(-1.0, &mut buffer, &WF_OPTS), b"-1.0");
assert_eq!(write_with_options::<f64, FORMAT>(1.0, &mut buffer, &WF_OPTS), b"+1.0");

assert_eq!(write_with_options::<i64, FORMAT>(-1, &mut buffer, &WI_OPTS), b"-1");
assert_eq!(write_with_options::<i64, FORMAT>(1, &mut buffer, &WI_OPTS), b"+1");
```
-->

```rust
fn required_mantissa_sign(self: Self, flag: bool) -> Self
```



## lexical_util::format_builder::NumberFormatBuilder::special_digit_separator

*Function*

Set if any digit separators are allowed in special (non-finite) values.

This enables leading, trailing, internal, and consecutive digit
separators for any special floats: for example, `N__a_N_` is considered
the same as `NaN`. Defaults to [`false`].

Using a digit separator of `_`.

| Input | Valid? |
|:-:|:-:|
| `nan` | ✔️ |
| `na_n` | ✔️ |
| `na_n_` | ✔️ |
| `na_nx` | ❌ |

# Used For

- Parse Float

<!-- TEST
```rust
const FMT: u128 = NumberFormatBuilder::new()
    .digit_separator(num::NonZeroU8::new(b'_'))
    .special_digit_separator(true)
    .build_strict();
assert_eq!(parse_with_options::<f64, FMT>(b"nan", &PF_OPTS).map(|x| x.is_nan()), Ok(true));
assert_eq!(parse_with_options::<f64, FMT>(b"na_n", &PF_OPTS).map(|x| x.is_nan()), Ok(true));
assert_eq!(parse_with_options::<f64, FMT>(b"na_n_", &PF_OPTS).map(|x| x.is_nan()), Ok(true));
assert_eq!(parse_with_options::<f64, FMT>(b"na_nx", &PF_OPTS), Err(Error::InvalidDigit(0)));
```
-->

```rust
fn special_digit_separator(self: Self, flag: bool) -> Self
```



