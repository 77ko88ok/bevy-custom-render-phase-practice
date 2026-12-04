**lexical_util > format_builder**

# Module: format_builder

## Contents

**Structs**

- [`NumberFormatBuilder`](#numberformatbuilder) - Validating builder for [`NumberFormat`] from the provided specifications.

---

## lexical_util::format_builder::NumberFormatBuilder

*Struct*

Validating builder for [`NumberFormat`] from the provided specifications.

Some of the core functionality includes support for:
- Digit separators: ignored characters used to make numbers more readable,
  such as `100,000`.
- Non-decimal radixes: writing or parsing numbers written in binary,
  hexadecimal, or other bases.
- Special numbers: disabling support for special floating-point, such as
  [`NaN`][f64::NAN].
- Number components: require signs, significant digits, and more.

Returns [`NumberFormat`] on calling [`build_strict`] if it was able to
compile the format, otherwise, returns [`None`].

[`NumberFormat`]: crate::NumberFormat
[`build_strict`]: Self::build_strict

# Examples

To create a format valid for Rust number literals, we can use the builder
API:

```rust
# #[cfg(feature = "format")] {
use core::num;

use lexical_util::{NumberFormat, NumberFormatBuilder};

// create the format for literal Rust floats
const RUST: u128 = NumberFormatBuilder::new()
   .digit_separator(num::NonZeroU8::new(b'_'))
   .required_digits(true)
   .no_positive_mantissa_sign(true)
   .no_special(true)
   .internal_digit_separator(true)
   .trailing_digit_separator(true)
   .consecutive_digit_separator(true)
   .build_strict();

// then, access the formats's properties
let format = NumberFormat::<{ RUST }> {};
assert!(format.no_positive_mantissa_sign());
assert!(format.no_special());
assert!(format.internal_digit_separator());
assert!(format.trailing_digit_separator());
assert!(format.consecutive_digit_separator());
assert!(!format.no_exponent_notation());
# }
```

# Fields

- [`digit_separator`]: Character to separate digits.
- [`mantissa_radix`]: Radix for mantissa digits.
- [`exponent_base`]: Base for the exponent.
- [`exponent_radix`]: Radix for the exponent digits.
- [`base_prefix`]: Optional character for the base prefix.
- [`base_suffix`]: Optional character for the base suffix.
- [`required_integer_digits`]: If digits are required before the decimal
  point.
- [`required_fraction_digits`]: If digits are required after the decimal
  point.
- [`required_exponent_digits`]: If digits are required after the exponent
  character.
- [`required_mantissa_digits`]: If at least 1 significant digit is required.
- [`no_positive_mantissa_sign`]: If positive sign before the mantissa is not
  allowed.
- [`required_mantissa_sign`]: If positive sign before the mantissa is
  required.
- [`no_exponent_notation`]: If exponent notation is not allowed.
- [`no_positive_exponent_sign`]: If positive sign before the exponent is not
  allowed.
- [`required_exponent_sign`]: If sign before the exponent is required.
- [`no_exponent_without_fraction`]: If exponent without fraction is not
  allowed.
- [`no_special`]: If special (non-finite) values are not allowed.
- [`case_sensitive_special`]: If special (non-finite) values are
  case-sensitive.
- [`no_integer_leading_zeros`]: If leading zeros before an integer are not
  allowed.
- [`no_float_leading_zeros`]: If leading zeros before a float are not
  allowed.
- [`required_exponent_notation`]: If exponent notation is required.
- [`case_sensitive_exponent`]: If exponent characters are case-sensitive.
- [`case_sensitive_base_prefix`]: If base prefixes are case-sensitive.
- [`case_sensitive_base_suffix`]: If base suffixes are case-sensitive.
- [`integer_internal_digit_separator`]: If digit separators are allowed
  between integer digits.
- [`fraction_internal_digit_separator`]: If digit separators are allowed
  between fraction digits.
- [`exponent_internal_digit_separator`]: If digit separators are allowed
  between exponent digits.
- [`integer_leading_digit_separator`]: If a digit separator is allowed
  before any integer digits.
- [`fraction_leading_digit_separator`]: If a digit separator is allowed
  before any fraction digits.
- [`exponent_leading_digit_separator`]: If a digit separator is allowed
  before any exponent digits.
- [`integer_trailing_digit_separator`]: If a digit separator is allowed
  after any integer digits.
- [`fraction_trailing_digit_separator`]: If a digit separator is allowed
  after any fraction digits.
- [`exponent_trailing_digit_separator`]: If a digit separator is allowed
  after any exponent digits.
- [`integer_consecutive_digit_separator`]: If multiple consecutive integer
  digit separators are allowed.
- [`fraction_consecutive_digit_separator`]: If multiple consecutive fraction
  digit separators are allowed.
- [`special_digit_separator`]: If any digit separators are allowed in
  special (non-finite) values.

# Write Integer Fields

No fields are used for writing integers.

# Parse Integer Fields

These fields are used for parsing integers:

- [`digit_separator`]: Character to separate digits.
- [`mantissa_radix`]: Radix for mantissa digits.
- [`base_prefix`]: Optional character for the base prefix.
- [`base_suffix`]: Optional character for the base suffix.
- [`no_positive_mantissa_sign`]: If positive sign before the mantissa is not
  allowed.
- [`required_mantissa_sign`]: If positive sign before the mantissa is
  required.
- [`no_integer_leading_zeros`]: If leading zeros before an integer are not
  allowed.
- [`integer_internal_digit_separator`]: If digit separators are allowed
  between integer digits.
- [`integer_leading_digit_separator`]:  If a digit separator is allowed
  before any integer digits.
- [`integer_trailing_digit_separator`]: If a digit separator is allowed
  after any integer digits.
- [`integer_consecutive_digit_separator`]: If multiple consecutive integer
  digit separators are allowed.

# Write Float Fields

These fields are used for writing floats:

- [`mantissa_radix`]: Radix for mantissa digits.
- [`exponent_base`]: Base for the exponent.
- [`exponent_radix`]: Radix for the exponent digits.
- [`no_positive_mantissa_sign`]: If positive sign before the mantissa is not
  allowed.
- [`required_mantissa_sign`]: If positive sign before the mantissa is
  required.
- [`no_exponent_notation`]: If exponent notation is not allowed.
- [`no_positive_exponent_sign`]: If positive sign before the exponent is not
  allowed.
- [`required_exponent_sign`]: If sign before the exponent is required.
- [`required_exponent_notation`]: If exponent notation is required.

# Parse Float Fields

These fields are used for parsing floats:

- [`digit_separator`]: Character to separate digits.
- [`mantissa_radix`]: Radix for mantissa digits.
- [`exponent_base`]: Base for the exponent.
- [`exponent_radix`]: Radix for the exponent digits.
- [`base_prefix`]: Optional character for the base prefix.
- [`base_suffix`]: Optional character for the base suffix.
- [`required_mantissa_digits`]: If at least 1 significant digit is required.
- [`required_integer_digits`]: If digits are required before the decimal
  point.
- [`required_fraction_digits`]: If digits are required after the decimal
  point.
- [`required_exponent_digits`]: If digits are required after the exponent
  character.
- [`no_positive_mantissa_sign`]: If positive sign before the mantissa is not
  allowed.
- [`required_mantissa_sign`]: If positive sign before the mantissa is
  required.
- [`no_exponent_notation`]: If exponent notation is not allowed.
- [`no_positive_exponent_sign`]: If positive sign before the exponent is not
  allowed.
- [`required_exponent_sign`]: If sign before the exponent is required.
- [`no_exponent_without_fraction`]: If exponent without fraction is not
  allowed.
- [`no_special`]: If special (non-finite) values are not allowed.
- [`case_sensitive_special`]: If special (non-finite) values are
  case-sensitive.
- [`no_integer_leading_zeros`]: If leading zeros before an integer are not
  allowed.
- [`no_float_leading_zeros`]: If leading zeros before a float are not
  allowed.
- [`required_exponent_notation`]: If exponent notation is required.
- [`case_sensitive_exponent`]: If exponent characters are case-sensitive.
- [`case_sensitive_base_prefix`]: If base prefixes are case-sensitive.
- [`case_sensitive_base_suffix`]: If base suffixes are case-sensitive.
- [`integer_internal_digit_separator`]: If digit separators are allowed
  between integer digits.
- [`fraction_internal_digit_separator`]: If digit separators are allowed
  between fraction digits.
- [`exponent_internal_digit_separator`]: If digit separators are allowed
  between exponent digits.
- [`integer_leading_digit_separator`]: If a digit separator is allowed
  before any integer digits.
- [`fraction_leading_digit_separator`]: If a digit separator is allowed
  before any fraction digits.
- [`exponent_leading_digit_separator`]: If a digit separator is allowed
  before any exponent digits.
- [`integer_trailing_digit_separator`]: If a digit separator is allowed
  after any integer digits.
- [`fraction_trailing_digit_separator`]: If a digit separator is allowed
  after any fraction digits.
- [`exponent_trailing_digit_separator`]: If a digit separator is allowed
  after any exponent digits.
- [`integer_consecutive_digit_separator`]: If multiple consecutive integer
  digit separators are allowed.
- [`fraction_consecutive_digit_separator`]: If multiple consecutive fraction
  digit separators are allowed.
- [`special_digit_separator`]: If any digit separators are allowed in
  special (non-finite) values.

[`exponent_base`]: Self::exponent_base
[`exponent_radix`]: Self::exponent_radix
[`mantissa_radix`]: Self::mantissa_radix

[`digit_separator`]: Self::digit_separator

[`required_integer_digits`]: Self::required_integer_digits

[`required_fraction_digits`]: Self::required_fraction_digits

[`required_exponent_digits`]: Self::required_exponent_digits

[`required_mantissa_digits`]: Self::required_mantissa_digits

[`no_positive_mantissa_sign`]: Self::no_positive_mantissa_sign

[`required_mantissa_sign`]: Self::required_mantissa_sign

[`no_exponent_notation`]: Self::no_exponent_notation

[`no_positive_exponent_sign`]: Self::no_positive_exponent_sign

[`required_exponent_sign`]: Self::required_exponent_sign

[`no_exponent_without_fraction`]: Self::no_exponent_without_fraction

[`no_special`]: Self::no_special

[`case_sensitive_special`]: Self::case_sensitive_special

[`no_integer_leading_zeros`]: Self::no_integer_leading_zeros

[`no_float_leading_zeros`]: Self::no_float_leading_zeros

[`required_exponent_notation`]: Self::required_exponent_notation

[`case_sensitive_exponent`]: Self::case_sensitive_exponent

[`integer_internal_digit_separator`]: Self::integer_internal_digit_separator

[`fraction_internal_digit_separator`]: Self::fraction_internal_digit_separator

[`exponent_internal_digit_separator`]: Self::exponent_internal_digit_separator

[`integer_leading_digit_separator`]: Self::integer_leading_digit_separator

[`fraction_leading_digit_separator`]: Self::fraction_leading_digit_separator

[`exponent_leading_digit_separator`]: Self::exponent_leading_digit_separator

[`integer_trailing_digit_separator`]: Self::integer_trailing_digit_separator

[`fraction_trailing_digit_separator`]: Self::fraction_trailing_digit_separator

[`exponent_trailing_digit_separator`]: Self::exponent_trailing_digit_separator

[`integer_consecutive_digit_separator`]: Self::integer_consecutive_digit_separator

[`fraction_consecutive_digit_separator`]: Self::fraction_consecutive_digit_separator

[`special_digit_separator`]: Self::special_digit_separator

[`base_prefix`]: Self::base_prefix
[`base_suffix`]: Self::base_suffix
[`case_sensitive_base_prefix`]: Self::case_sensitive_base_prefix
[`case_sensitive_base_suffix`]: Self::case_sensitive_base_suffix

**Methods:**

- `fn new() -> Self` - Create new [`NumberFormatBuilder`] with default arguments.
- `fn binary() -> u128` - Create number format for standard, binary number.
- `fn octal() -> u128` - Create number format for standard, octal number.
- `fn decimal() -> u128` - Create number format for standard, decimal number.
- `fn hexadecimal() -> u128` - Create number format for standard, hexadecimal number.
- `fn from_radix(radix: u8) -> u128` - Create number format from radix.
- `fn get_digit_separator(self: &Self) -> OptionU8` - Get the digit separator for the number format.
- `fn get_mantissa_radix(self: &Self) -> u8` - Get the radix for mantissa digits.
- `fn get_exponent_base(self: &Self) -> OptionU8` - Get the radix for the exponent.
- `fn get_exponent_radix(self: &Self) -> OptionU8` - Get the radix for exponent digits.
- `fn get_base_prefix(self: &Self) -> OptionU8` - Get the optional character for the base prefix.
- `fn get_base_suffix(self: &Self) -> OptionU8` - Get the optional character for the base suffix.
- `fn get_required_integer_digits(self: &Self) -> bool` - Get if digits are required before the decimal point.
- `fn get_required_fraction_digits(self: &Self) -> bool` - Get if digits are required after the decimal point, if the decimal point
- `fn get_required_exponent_digits(self: &Self) -> bool` - Get if digits are required after the exponent character, if the exponent
- `fn get_required_mantissa_digits(self: &Self) -> bool` - Get if at least 1 significant digit is required.
- `fn get_no_positive_mantissa_sign(self: &Self) -> bool` - Get if a positive sign before the mantissa is not allowed.
- `fn get_required_mantissa_sign(self: &Self) -> bool` - Get if a sign symbol before the mantissa is required.
- `fn get_no_exponent_notation(self: &Self) -> bool` - Get if exponent notation is not allowed.
- `fn get_no_positive_exponent_sign(self: &Self) -> bool` - Get if a positive sign before the exponent is not allowed.
- `fn get_required_exponent_sign(self: &Self) -> bool` - Get if a sign symbol before the exponent is required.
- `fn get_no_exponent_without_fraction(self: &Self) -> bool` - Get if an exponent without fraction is not allowed.
- `fn get_no_special(self: &Self) -> bool` - Get if special (non-finite) values are not allowed.
- `fn get_case_sensitive_special(self: &Self) -> bool` - Get if special (non-finite) values are case-sensitive.
- `fn get_no_integer_leading_zeros(self: &Self) -> bool` - Get if leading zeros before an integer are not allowed.
- `fn get_no_float_leading_zeros(self: &Self) -> bool` - Get if leading zeros before a float are not allowed.
- `fn get_required_exponent_notation(self: &Self) -> bool` - Get if exponent notation is required.
- `fn get_case_sensitive_exponent(self: &Self) -> bool` - Get if exponent characters are case-sensitive.
- `fn get_case_sensitive_base_prefix(self: &Self) -> bool` - Get if base prefixes are case-sensitive.
- `fn get_case_sensitive_base_suffix(self: &Self) -> bool` - Get if base suffixes are case-sensitive.
- `fn get_integer_internal_digit_separator(self: &Self) -> bool` - Get if digit separators are allowed between integer digits.
- `fn get_fraction_internal_digit_separator(self: &Self) -> bool` - Get if digit separators are allowed between fraction digits.
- `fn get_exponent_internal_digit_separator(self: &Self) -> bool` - Get if digit separators are allowed between exponent digits.
- `fn get_integer_leading_digit_separator(self: &Self) -> bool` - Get if a digit separator is allowed before any integer digits.
- `fn get_fraction_leading_digit_separator(self: &Self) -> bool` - Get if a digit separator is allowed before any fraction digits.
- `fn get_exponent_leading_digit_separator(self: &Self) -> bool` - Get if a digit separator is allowed before any exponent digits.
- `fn get_integer_trailing_digit_separator(self: &Self) -> bool` - Get if a digit separator is allowed after any integer digits.
- `fn get_fraction_trailing_digit_separator(self: &Self) -> bool` - Get if a digit separator is allowed after any fraction digits.
- `fn get_exponent_trailing_digit_separator(self: &Self) -> bool` - Get if a digit separator is allowed after any exponent digits.
- `fn get_integer_consecutive_digit_separator(self: &Self) -> bool` - Get if multiple consecutive integer digit separators are allowed.
- `fn get_fraction_consecutive_digit_separator(self: &Self) -> bool` - Get if multiple consecutive fraction digit separators are allowed.
- `fn get_exponent_consecutive_digit_separator(self: &Self) -> bool` - Get if multiple consecutive exponent digit separators are allowed.
- `fn get_special_digit_separator(self: &Self) -> bool` - Get if any digit separators are allowed in special (non-finite) values.
- `fn digit_separator(self: Self, character: OptionU8) -> Self` - Set the digit separator for the number format.
- `fn radix(self: Self, radix: u8) -> Self` - Alias for [`mantissa radix`][Self::mantissa_radix].
- `fn mantissa_radix(self: Self, radix: u8) -> Self` - Set the radix for mantissa digits.
- `fn exponent_base(self: Self, base: OptionU8) -> Self` - Set the radix for the exponent.
- `fn exponent_radix(self: Self, radix: OptionU8) -> Self` - Set the radix for exponent digits.
- `fn base_prefix(self: Self, base_prefix: OptionU8) -> Self` - Set the optional character for the base prefix.
- `fn base_suffix(self: Self, base_suffix: OptionU8) -> Self` - Set the optional character for the base suffix.
- `fn required_integer_digits(self: Self, flag: bool) -> Self` - Set if digits are required before the decimal point.
- `fn required_fraction_digits(self: Self, flag: bool) -> Self` - Set if digits are required after the decimal point, if the decimal point
- `fn required_exponent_digits(self: Self, flag: bool) -> Self` - Set if digits are required after the exponent character, if the exponent
- `fn required_mantissa_digits(self: Self, flag: bool) -> Self` - Set if at least 1 significant digit is required.
- `fn required_digits(self: Self, flag: bool) -> Self` - Set if digits are required for all float components.
- `fn no_positive_mantissa_sign(self: Self, flag: bool) -> Self` - Set if a positive sign before the mantissa is not allowed.
- `fn required_mantissa_sign(self: Self, flag: bool) -> Self` - Set if a sign symbol before the mantissa is required.
- `fn no_exponent_notation(self: Self, flag: bool) -> Self` - Set if exponent notation is not allowed.
- `fn no_positive_exponent_sign(self: Self, flag: bool) -> Self` - Set if a positive sign before the exponent is not allowed.
- `fn required_exponent_sign(self: Self, flag: bool) -> Self` - Set if a sign symbol before the exponent is required.
- `fn no_exponent_without_fraction(self: Self, flag: bool) -> Self` - Set if an exponent without fraction is not allowed.
- `fn no_special(self: Self, flag: bool) -> Self` - Set if special (non-finite) values are not allowed.
- `fn case_sensitive_special(self: Self, flag: bool) -> Self` - Set if special (non-finite) values are case-sensitive.
- `fn no_integer_leading_zeros(self: Self, flag: bool) -> Self` - Set if leading zeros before an integer are not allowed.
- `fn no_float_leading_zeros(self: Self, flag: bool) -> Self` - Set if leading zeros before a float are not allowed.
- `fn required_exponent_notation(self: Self, flag: bool) -> Self` - Set if exponent notation is required.
- `fn case_sensitive_exponent(self: Self, flag: bool) -> Self` - Set if exponent characters are case-sensitive.
- `fn case_sensitive_base_prefix(self: Self, flag: bool) -> Self` - Set if base prefixes are case-sensitive.
- `fn case_sensitive_base_suffix(self: Self, flag: bool) -> Self` - Set if base suffixes are case-sensitive.
- `fn integer_internal_digit_separator(self: Self, flag: bool) -> Self` - Set if digit separators are allowed between integer digits.
- `fn fraction_internal_digit_separator(self: Self, flag: bool) -> Self` - Set if digit separators are allowed between fraction digits.
- `fn exponent_internal_digit_separator(self: Self, flag: bool) -> Self` - Set if digit separators are allowed between exponent digits.
- `fn internal_digit_separator(self: Self, flag: bool) -> Self` - Set all internal digit separator flags.
- `fn integer_leading_digit_separator(self: Self, flag: bool) -> Self` - Set if a digit separator is allowed before any integer digits.
- `fn fraction_leading_digit_separator(self: Self, flag: bool) -> Self` - Set if a digit separator is allowed before any fraction digits.
- `fn exponent_leading_digit_separator(self: Self, flag: bool) -> Self` - Set if a digit separator is allowed before any exponent digits.
- `fn leading_digit_separator(self: Self, flag: bool) -> Self` - Set all leading digit separator flags.
- `fn integer_trailing_digit_separator(self: Self, flag: bool) -> Self` - Set if a digit separator is allowed after any integer digits.
- `fn fraction_trailing_digit_separator(self: Self, flag: bool) -> Self` - Set if a digit separator is allowed after any fraction digits.
- `fn exponent_trailing_digit_separator(self: Self, flag: bool) -> Self` - Set if a digit separator is allowed after any exponent digits.
- `fn trailing_digit_separator(self: Self, flag: bool) -> Self` - Set all trailing digit separator flags.
- `fn integer_consecutive_digit_separator(self: Self, flag: bool) -> Self` - Set if multiple consecutive integer digit separators are allowed.
- `fn fraction_consecutive_digit_separator(self: Self, flag: bool) -> Self` - Set if multiple consecutive fraction digit separators are allowed.
- `fn exponent_consecutive_digit_separator(self: Self, flag: bool) -> Self` - Set if multiple consecutive exponent digit separators are allowed.
- `fn consecutive_digit_separator(self: Self, flag: bool) -> Self` - Set all consecutive digit separator flags.
- `fn special_digit_separator(self: Self, flag: bool) -> Self` - Set if any digit separators are allowed in special (non-finite) values.
- `fn digit_separator_flags(self: Self, flag: bool) -> Self` - Allow digit separators in all locations for all components.
- `fn integer_digit_separator_flags(self: Self, flag: bool) -> Self` - Set all integer digit separator flag masks.
- `fn fraction_digit_separator_flags(self: Self, flag: bool) -> Self` - Set all fraction digit separator flag masks.
- `fn exponent_digit_separator_flags(self: Self, flag: bool) -> Self` - Set all exponent digit separator flag masks.
- `fn build_unchecked(self: &Self) -> u128` - Create 128-bit, packed number format struct from builder options.
- `fn build_strict(self: &Self) -> u128` - Build the packed number format, panicking if the builder is invalid.
- `fn build(self: &Self) -> u128` - Create 128-bit, packed number format struct from builder options.
- `fn rebuild(format: u128) -> Self` - Re-create builder from format.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



