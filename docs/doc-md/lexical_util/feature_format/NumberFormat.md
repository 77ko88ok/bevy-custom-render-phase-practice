**lexical_util > feature_format > NumberFormat**

# Module: feature_format::NumberFormat

## Contents

**Functions**

- [`base_prefix`](#base_prefix) - Get the optional character for the base prefix.
- [`base_suffix`](#base_suffix) - Get the optional character for the base suffix.
- [`case_sensitive_base_prefix`](#case_sensitive_base_prefix) - Get if base prefixes are case-sensitive.
- [`case_sensitive_base_suffix`](#case_sensitive_base_suffix) - Get if base suffixes are case-sensitive.
- [`case_sensitive_exponent`](#case_sensitive_exponent) - Get if exponent characters are case-sensitive.
- [`case_sensitive_special`](#case_sensitive_special) - Get if special (non-finite) values are case-sensitive.
- [`consecutive_digit_separator`](#consecutive_digit_separator) - Get if multiple consecutive digit separators are allowed.
- [`digit_separator`](#digit_separator) - Get the digit separator for the number format.
- [`exponent_base`](#exponent_base) - Get the radix for the exponent.
- [`exponent_consecutive_digit_separator`](#exponent_consecutive_digit_separator) - Get if multiple consecutive exponent digit separators are allowed.
- [`exponent_internal_digit_separator`](#exponent_internal_digit_separator) - Get if digit separators are allowed between exponent digits.
- [`exponent_leading_digit_separator`](#exponent_leading_digit_separator) - Get if a digit separator is allowed before any exponent digits.
- [`exponent_radix`](#exponent_radix) - Get the radix for exponent digits.
- [`exponent_trailing_digit_separator`](#exponent_trailing_digit_separator) - Get if a digit separator is allowed after any exponent digits.
- [`fraction_consecutive_digit_separator`](#fraction_consecutive_digit_separator) - Get if multiple consecutive fraction digit separators are allowed.
- [`fraction_internal_digit_separator`](#fraction_internal_digit_separator) - Get if digit separators are allowed between fraction digits.
- [`fraction_leading_digit_separator`](#fraction_leading_digit_separator) - Get if a digit separator is allowed before any fraction digits.
- [`fraction_trailing_digit_separator`](#fraction_trailing_digit_separator) - Get if a digit separator is allowed after any fraction digits.
- [`integer_consecutive_digit_separator`](#integer_consecutive_digit_separator) - Get if multiple consecutive integer digit separators are allowed.
- [`integer_internal_digit_separator`](#integer_internal_digit_separator) - Get if digit separators are allowed between integer digits.
- [`integer_leading_digit_separator`](#integer_leading_digit_separator) - Get if a digit separator is allowed before any integer digits.
- [`integer_trailing_digit_separator`](#integer_trailing_digit_separator) - Get if a digit separator is allowed after any integer digits.
- [`internal_digit_separator`](#internal_digit_separator) - Get if digit separators are allowed between digits.
- [`is_valid`](#is_valid) - Determine if the number format is valid.
- [`leading_digit_separator`](#leading_digit_separator) - Get if a digit separator is allowed before any digits.
- [`mantissa_radix`](#mantissa_radix) - Get the radix for mantissa digits.
- [`no_exponent_notation`](#no_exponent_notation) - Get if exponent notation is not allowed.
- [`no_exponent_without_fraction`](#no_exponent_without_fraction) - Get if an exponent without fraction is not allowed.
- [`no_float_leading_zeros`](#no_float_leading_zeros) - Get if leading zeros before a float are not allowed.
- [`no_integer_leading_zeros`](#no_integer_leading_zeros) - Get if leading zeros before an integer are not allowed.
- [`no_positive_exponent_sign`](#no_positive_exponent_sign) - Get if a positive sign before the exponent is not allowed.
- [`no_positive_mantissa_sign`](#no_positive_mantissa_sign) - Get if a positive sign before the mantissa is not allowed.
- [`no_special`](#no_special) - Get if special (non-finite) values are not allowed.
- [`required_digits`](#required_digits) - Get if at least 1 digit in the number is required.
- [`required_exponent_digits`](#required_exponent_digits) - Get if digits are required after the exponent character.
- [`required_exponent_notation`](#required_exponent_notation) - Get if exponent notation is required.
- [`required_exponent_sign`](#required_exponent_sign) - Get if a sign symbol before the exponent is required.
- [`required_fraction_digits`](#required_fraction_digits) - Get if digits are required after the decimal point.
- [`required_integer_digits`](#required_integer_digits) - Get if digits are required before the decimal point.
- [`required_mantissa_digits`](#required_mantissa_digits) - Get if at least 1 significant digit is required.
- [`required_mantissa_sign`](#required_mantissa_sign) - Get if a sign symbol before the mantissa is required.
- [`special_digit_separator`](#special_digit_separator) - Get if any digit separators are allowed in special (non-finite) values.
- [`trailing_digit_separator`](#trailing_digit_separator) - Get if a digit separator is allowed after any digits.

---

## lexical_util::feature_format::NumberFormat::base_prefix

*Function*

Get the optional character for the base prefix.

This character will come after a leading zero, so for example
setting the base prefix to `x` means that a leading `0x` will
be ignore, if present. Can only be modified with
[`feature`][crate#features] `power-of-two` or `radix` along with
`format`. Defaults to `0`, or no base prefix allowed.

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
fn base_prefix(self: &Self) -> u8
```



## lexical_util::feature_format::NumberFormat::base_suffix

*Function*

Get the optional character for the base suffix.

This character will at the end of the buffer, so for example
setting the base prefix to `x` means that a trailing `x` will
be ignored, if present.  Can only be modified with
[`feature`][crate#features] `power-of-two` or `radix` along with
`format`. Defaults to `0`, or no base suffix allowed.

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
fn base_suffix(self: &Self) -> u8
```



## lexical_util::feature_format::NumberFormat::case_sensitive_base_prefix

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
fn case_sensitive_base_prefix(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::case_sensitive_base_suffix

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
fn case_sensitive_base_suffix(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::case_sensitive_exponent

*Function*

Get if exponent characters are case-sensitive.

If set to [`true`], then the exponent character `e` would be considered
the different from `E`. Can only be modified with
[`feature`][crate#features] `format`. Defaults to [`false`].

# Used For

- Parse Float

```rust
fn case_sensitive_exponent(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::case_sensitive_special

*Function*

Get if special (non-finite) values are case-sensitive.

If set to [`true`], then `NaN` and `nan` are treated as the same value
([Not a Number][f64::NAN]). Can only be modified with
[`feature`][crate#features] `format`. Defaults to [`false`].

# Used For

- Parse Float

```rust
fn case_sensitive_special(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::consecutive_digit_separator

*Function*

Get if multiple consecutive digit separators are allowed.

This is equivalent to any of [`integer_consecutive_digit_separator`],
[`fraction_consecutive_digit_separator`], or
[`exponent_consecutive_digit_separator`] being set.

[`integer_consecutive_digit_separator`]: Self::integer_consecutive_digit_separator
[`fraction_consecutive_digit_separator`]: Self::fraction_consecutive_digit_separator
[`exponent_consecutive_digit_separator`]: Self::exponent_consecutive_digit_separator

```rust
fn consecutive_digit_separator(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::digit_separator

*Function*

Get the digit separator for the number format.

Digit separators are frequently used in number literals to group
digits: `1,000,000` is a lot more readable than `1000000`, but
the `,` characters should be ignored in the parsing of the number.

Can only be modified with [`feature`][crate#features] `format`. Defaults
to `0`, or no digit separators allowed.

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
fn digit_separator(self: &Self) -> u8
```



## lexical_util::feature_format::NumberFormat::exponent_base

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
fn exponent_base(self: &Self) -> u32
```



## lexical_util::feature_format::NumberFormat::exponent_consecutive_digit_separator

*Function*

Get if multiple consecutive exponent digit separators are allowed.

That is, using `_` as a digit separator `__` would be allowed where any
digit separators (leading, trailing, internal) are allowed in the
exponent. Can only be modified with [`feature`][crate#features]
`format`. Defaults to [`false`].

# Used For

- Parse Float

```rust
fn exponent_consecutive_digit_separator(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::exponent_internal_digit_separator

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
fn exponent_internal_digit_separator(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::exponent_leading_digit_separator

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
fn exponent_leading_digit_separator(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::exponent_radix

*Function*

Get the radix for exponent digits.

This is only used for the exponent digits. We assume the radix for the
significant digits ([`mantissa_radix`][Self::mantissa_radix]) is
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
fn exponent_radix(self: &Self) -> u32
```



## lexical_util::feature_format::NumberFormat::exponent_trailing_digit_separator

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
fn exponent_trailing_digit_separator(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::fraction_consecutive_digit_separator

*Function*

Get if multiple consecutive fraction digit separators are allowed.

That is, using `_` as a digit separator `__` would be allowed where any
digit separators (leading, trailing, internal) are allowed in the
fraction. Can only be modified with [`feature`][crate#features]
`format`. Defaults to [`false`].

# Used For

- Parse Float

```rust
fn fraction_consecutive_digit_separator(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::fraction_internal_digit_separator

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
fn fraction_internal_digit_separator(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::fraction_leading_digit_separator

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
fn fraction_leading_digit_separator(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::fraction_trailing_digit_separator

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
fn fraction_trailing_digit_separator(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::integer_consecutive_digit_separator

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
fn integer_consecutive_digit_separator(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::integer_internal_digit_separator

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
fn integer_internal_digit_separator(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::integer_leading_digit_separator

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
fn integer_leading_digit_separator(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::integer_trailing_digit_separator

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
fn integer_trailing_digit_separator(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::internal_digit_separator

*Function*

Get if digit separators are allowed between digits.

This will not consider an input of only the digit separator
to be a valid separator: the digit separator must be surrounded by
digits. This is equivalent to any of [`integer_internal_digit_separator`],
[`fraction_internal_digit_separator`], or
[`exponent_internal_digit_separator`] being set.

[`integer_internal_digit_separator`]: Self::integer_internal_digit_separator
[`fraction_internal_digit_separator`]: Self::fraction_internal_digit_separator
[`exponent_internal_digit_separator`]: Self::exponent_internal_digit_separator

```rust
fn internal_digit_separator(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::is_valid

*Function*

Determine if the number format is valid.

```rust
fn is_valid(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::leading_digit_separator

*Function*

Get if a digit separator is allowed before any digits.

This will consider an input of only the digit separator
to be a identical to empty input. This is equivalent to
any of [`integer_leading_digit_separator`],
[`fraction_leading_digit_separator`], or
[`exponent_leading_digit_separator`] being set.

[`integer_leading_digit_separator`]: Self::integer_leading_digit_separator
[`fraction_leading_digit_separator`]: Self::fraction_leading_digit_separator
[`exponent_leading_digit_separator`]: Self::exponent_leading_digit_separator

```rust
fn leading_digit_separator(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::mantissa_radix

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
fn mantissa_radix(self: &Self) -> u32
```



## lexical_util::feature_format::NumberFormat::no_exponent_notation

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
fn no_exponent_notation(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::no_exponent_without_fraction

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
fn no_exponent_without_fraction(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::no_float_leading_zeros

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
fn no_float_leading_zeros(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::no_integer_leading_zeros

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
fn no_integer_leading_zeros(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::no_positive_exponent_sign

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
fn no_positive_exponent_sign(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::no_positive_mantissa_sign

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
fn no_positive_mantissa_sign(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::no_special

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
fn no_special(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::required_digits

*Function*

Get if at least 1 digit in the number is required.

This requires either [`mantissa`] or [`exponent`] digits.

[`mantissa`]: Self::required_mantissa_digits
[`exponent`]: Self::required_exponent_digits

```rust
fn required_digits(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::required_exponent_digits

*Function*

Get if digits are required after the exponent character.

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
fn required_exponent_digits(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::required_exponent_notation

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
fn required_exponent_notation(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::required_exponent_sign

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
fn required_exponent_sign(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::required_fraction_digits

*Function*

Get if digits are required after the decimal point.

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
fn required_fraction_digits(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::required_integer_digits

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
fn required_integer_digits(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::required_mantissa_digits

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
| `` | ❌ |

# Used For

- Parse Float

```rust
fn required_mantissa_digits(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::required_mantissa_sign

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
fn required_mantissa_sign(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::special_digit_separator

*Function*

Get if any digit separators are allowed in special (non-finite) values.

This enables leading, trailing, internal, and consecutive digit
separators for any special floats: for example, `N__a_N_` is considered
the same as `NaN`. Can only be modified with [`feature`][crate#features]
`format`. Defaults to [`false`].

# Used For

- Parse Float

```rust
fn special_digit_separator(self: &Self) -> bool
```



## lexical_util::feature_format::NumberFormat::trailing_digit_separator

*Function*

Get if a digit separator is allowed after any digits.

This will consider an input of only the digit separator
to be a identical to empty input. This is equivalent to
any of [`integer_trailing_digit_separator`],
[`fraction_trailing_digit_separator`], or
[`exponent_trailing_digit_separator`] being set.

[`integer_trailing_digit_separator`]: Self::integer_trailing_digit_separator
[`fraction_trailing_digit_separator`]: Self::fraction_trailing_digit_separator
[`exponent_trailing_digit_separator`]: Self::exponent_trailing_digit_separator

```rust
fn trailing_digit_separator(self: &Self) -> bool
```



