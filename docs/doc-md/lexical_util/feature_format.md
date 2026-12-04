**lexical_util > feature_format**

# Module: feature_format

## Contents

**Structs**

- [`NumberFormat`](#numberformat) - Helper to access features from the packed format struct.

---

## lexical_util::feature_format::NumberFormat

*Struct*

Helper to access features from the packed format struct.

This contains accessory methods to read the formatting settings
without using bitmasks directly on the underlying packed struct.

Some of the core functionality includes support for:
- Digit separators: ignored characters used to make numbers more readable,
  such as `100,000`.
- Non-decimal radixes: writing or parsing numbers written in binary,
  hexadecimal, or other bases.
- Special numbers: disabling support for special floating-point, such as
  [`NaN`][f64::NAN].
- Number components: require signs, significant digits, and more.

This should always be constructed via [`NumberFormatBuilder`].
See [`NumberFormatBuilder`] for the fields for the packed struct.

# Examples

```rust
# #[cfg(feature = "format")] {
use lexical_util::format::{RUST_LITERAL, NumberFormat};

let format = NumberFormat::<{ RUST_LITERAL }> {};
assert!(format.no_positive_mantissa_sign());
assert!(format.no_special());
assert!(format.internal_digit_separator());
assert!(format.trailing_digit_separator());
assert!(format.consecutive_digit_separator());
assert!(!format.no_exponent_notation());
# }
```

**Generic Parameters:**
- const FORMAT

**Unit Struct**

**Methods:**

- `fn new() -> Self` - Create new instance (for methods and validation).
- `fn is_valid(self: &Self) -> bool` - Determine if the number format is valid.
- `fn error(self: &Self) -> Error` - Get the error type from the format.
- `fn is_valid_radix(self: &Self) -> bool` - Determine if the radixes in the number format are valid.
- `fn error_radix(self: &Self) -> Error` - Get the error type from the radix-only for the format.
- `fn required_integer_digits(self: &Self) -> bool` - Get if digits are required before the decimal point.
- `fn required_fraction_digits(self: &Self) -> bool` - Get if digits are required after the decimal point.
- `fn required_exponent_digits(self: &Self) -> bool` - Get if digits are required after the exponent character.
- `fn required_mantissa_digits(self: &Self) -> bool` - Get if at least 1 significant digit is required.
- `fn required_digits(self: &Self) -> bool` - Get if at least 1 digit in the number is required.
- `fn no_positive_mantissa_sign(self: &Self) -> bool` - Get if a positive sign before the mantissa is not allowed.
- `fn required_mantissa_sign(self: &Self) -> bool` - Get if a sign symbol before the mantissa is required.
- `fn no_exponent_notation(self: &Self) -> bool` - Get if exponent notation is not allowed.
- `fn no_positive_exponent_sign(self: &Self) -> bool` - Get if a positive sign before the exponent is not allowed.
- `fn required_exponent_sign(self: &Self) -> bool` - Get if a sign symbol before the exponent is required.
- `fn no_exponent_without_fraction(self: &Self) -> bool` - Get if an exponent without fraction is not allowed.
- `fn no_special(self: &Self) -> bool` - Get if special (non-finite) values are not allowed.
- `fn case_sensitive_special(self: &Self) -> bool` - Get if special (non-finite) values are case-sensitive.
- `fn no_integer_leading_zeros(self: &Self) -> bool` - Get if leading zeros before an integer are not allowed.
- `fn no_float_leading_zeros(self: &Self) -> bool` - Get if leading zeros before a float are not allowed.
- `fn required_exponent_notation(self: &Self) -> bool` - Get if exponent notation is required.
- `fn case_sensitive_exponent(self: &Self) -> bool` - Get if exponent characters are case-sensitive.
- `fn case_sensitive_base_prefix(self: &Self) -> bool` - Get if base prefixes are case-sensitive.
- `fn case_sensitive_base_suffix(self: &Self) -> bool` - Get if base suffixes are case-sensitive.
- `fn integer_internal_digit_separator(self: &Self) -> bool` - Get if digit separators are allowed between integer digits.
- `fn fraction_internal_digit_separator(self: &Self) -> bool` - Get if digit separators are allowed between fraction digits.
- `fn exponent_internal_digit_separator(self: &Self) -> bool` - Get if digit separators are allowed between exponent digits.
- `fn internal_digit_separator(self: &Self) -> bool` - Get if digit separators are allowed between digits.
- `fn integer_leading_digit_separator(self: &Self) -> bool` - Get if a digit separator is allowed before any integer digits.
- `fn fraction_leading_digit_separator(self: &Self) -> bool` - Get if a digit separator is allowed before any fraction digits.
- `fn exponent_leading_digit_separator(self: &Self) -> bool` - Get if a digit separator is allowed before any exponent digits.
- `fn leading_digit_separator(self: &Self) -> bool` - Get if a digit separator is allowed before any digits.
- `fn integer_trailing_digit_separator(self: &Self) -> bool` - Get if a digit separator is allowed after any integer digits.
- `fn fraction_trailing_digit_separator(self: &Self) -> bool` - Get if a digit separator is allowed after any fraction digits.
- `fn exponent_trailing_digit_separator(self: &Self) -> bool` - Get if a digit separator is allowed after any exponent digits.
- `fn trailing_digit_separator(self: &Self) -> bool` - Get if a digit separator is allowed after any digits.
- `fn integer_consecutive_digit_separator(self: &Self) -> bool` - Get if multiple consecutive integer digit separators are allowed.
- `fn fraction_consecutive_digit_separator(self: &Self) -> bool` - Get if multiple consecutive fraction digit separators are allowed.
- `fn exponent_consecutive_digit_separator(self: &Self) -> bool` - Get if multiple consecutive exponent digit separators are allowed.
- `fn consecutive_digit_separator(self: &Self) -> bool` - Get if multiple consecutive digit separators are allowed.
- `fn special_digit_separator(self: &Self) -> bool` - Get if any digit separators are allowed in special (non-finite) values.
- `fn digit_separator(self: &Self) -> u8` - Get the digit separator for the number format.
- `fn has_digit_separator(self: &Self) -> bool` - Get if the format has a digit separator.
- `fn base_prefix(self: &Self) -> u8` - Get the optional character for the base prefix.
- `fn has_base_prefix(self: &Self) -> bool` - Get if the format has a base suffix.
- `fn base_suffix(self: &Self) -> u8` - Get the optional character for the base suffix.
- `fn has_base_suffix(self: &Self) -> bool` - Get if the format has a base suffix.
- `fn mantissa_radix(self: &Self) -> u32` - Get the radix for mantissa digits.
- `fn radix(self: &Self) -> u32` - Get the radix for the significant digits.
- `fn radix2(self: &Self) -> u32` - Get the `radix^2` for the significant digits.
- `fn radix4(self: &Self) -> u32` - Get the `radix^4` for the significant digits.
- `fn radix8(self: &Self) -> u32` - Get the `radix^8` for the significant digits.
- `fn exponent_base(self: &Self) -> u32` - Get the radix for the exponent.
- `fn exponent_radix(self: &Self) -> u32` - Get the radix for exponent digits.
- `fn flags(self: &Self) -> u128` - Get the flags from the number format.
- `fn interface_flags(self: &Self) -> u128` - Get the interface flags from the number format.
- `fn digit_separator_flags(self: &Self) -> u128` - Get the digit separator flags from the number format.
- `fn exponent_flags(self: &Self) -> u128` - Get the exponent flags from the number format.
- `fn integer_digit_separator_flags(self: &Self) -> u128` - Get the integer digit separator flags from the number format.
- `fn fraction_digit_separator_flags(self: &Self) -> u128` - Get the fraction digit separator flags from the number format.
- `fn exponent_digit_separator_flags(self: &Self) -> u128` - Get the exponent digit separator flags from the number format.
- `fn builder() -> NumberFormatBuilder` - Get [`NumberFormatBuilder`] as a static function.
- `fn rebuild() -> NumberFormatBuilder` - Create [`NumberFormatBuilder`] using existing values.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



