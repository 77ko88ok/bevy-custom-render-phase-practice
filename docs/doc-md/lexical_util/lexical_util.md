**lexical_util**

# Module: lexical_util

## Contents

**Modules**

- [`algorithm`](#algorithm) - Simple, shared algorithms for slices and iterators.
- [`ascii`](#ascii) - Utilities for working with ASCII characters.
- [`digit`](#digit) - Utilities to process digits.
- [`div128`](#div128) - Optimized division algorithms for u128.
- [`extended_float`](#extended_float) - Extended precision floating-point type.
- [`format`](#format) - The creation and processing of number format packed structs.
- [`iterator`](#iterator) - Specialized iterator traits.
- [`mul`](#mul) - Fast multiplication routines.
- [`num`](#num) - Utilities for Rust numbers.
- [`options`](#options) - Shared traits for the options API.
- [`result`](#result) - Result type for numeric parsing functions.
- [`step`](#step) - The maximum digits that can be held in a u64 for a given radix without

**Macros**

- [`from_lexical`](#from_lexical) - Define the [`FromLexical`] trait.
- [`from_lexical_with_options`](#from_lexical_with_options) - Define the [`FromLexicalWithOptions`] trait.
- [`to_lexical`](#to_lexical) - Define the [`ToLexical`] trait.
- [`to_lexical_with_options`](#to_lexical_with_options) - Define the [`ToLexicalWithOptions`] trait.

---

## Module: algorithm

Simple, shared algorithms for slices and iterators.



## Module: ascii

Utilities for working with ASCII characters.



## Module: digit

Utilities to process digits.

This both contains routines to convert to and from digits,
as well as iterate over digits while skipping digit separators.



## Module: div128

Optimized division algorithms for u128.

# Fast Algorithms

The more optimized algorithms for calculating the divisor constants are
based off of the paper "Division by Invariant Integers Using
Multiplication", by T. Granlund and P. Montgomery, in "Proc. of the
SIGPLAN94 Conference on Programming Language Design and Implementation",
available online [here](https://gmplib.org/~tege/divcnst-pldi94.pdf).

This approach is derived from the Rust algorithm for formatting 128-bit
values, and therefore is similarly dual-licensed under MIT/Apache-2.0.

# Fallback Algorithms

The slower algorithms in this module are derived off of `dtolnay/itoa`
and Rust's compiler-builtins crate. This copies a specific
path of LLVM's `__udivmodti4` intrinsic, which does division/
modulus for u128 in a single step. Rust implements both division
and modulus in terms of this intrinsic, but calls the intrinsic
twice for subsequent division and modulus operations on the same
dividend/divisor, leading to significant performance overhead.

This module calculates the optimal divisors for each radix,
and exports a general-purpose division algorithm for u128 where
the divisor can fit in a u64. The moderate algorithm is derived from
dtolnay/itoa, which can be found
[here](https://github.com/dtolnay/itoa/blob/master/src/udiv128.rs), which
in turn is derived from Rust's compiler-builtins crate, which can be found
[here](https://github.com/rust-lang-nursery/compiler-builtins/blob/master/src/int/udiv.rs).

Licensing for these routines is therefore subject to an MIT/Illinois
dual license (a BSD-like license), while the rest of the module is
subject to an MIT/Apache-2.0 dual-license.

# Generation

See [`etc/div128.py`] for the script to generate the divisors and the
constants, and the division algorithm.

[`etc/div128.py`]: https://github.com/Alexhuszagh/rust-lexical/blob/main/lexical-util/etc/div128.py



## Module: extended_float

Extended precision floating-point type.

Also contains helpers to convert to and from native rust floats.
This representation stores the mantissa as a 64-bit unsigned integer,
and the exponent as a 32-bit unsigned integer, allowed ~80 bits of
precision (only 16 bits of the 32-bit integer are used, u32 is used
for performance). Since there is no storage for the sign bit,
this only works for positive floats.



## Module: format

The creation and processing of number format packed structs.

This creates the format specification as a 128-bit packed struct,
represented as a [`u128`] through the [`NumberFormatBuilder`] and
with helpers to access format options through [`NumberFormat`].

This has a consistent API whether or not the [`format`][crate#features]
feature is enabled, however, most functionality will be disabled if the
feature is not enabled.

# Creating Formats

Formats can be created through [`NumberFormatBuilder`]:

```rust
# #[cfg(feature = "format")] {
use core::num;

use lexical_util::{NumberFormat, NumberFormatBuilder};

// create the format for literal Rustt floats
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

These pre-built formats can then be used for [`FromLexicalWithOptions`]
and [`ToLexicalWithOptions`] conversions.

# Pre-Defined Formats

These are the pre-defined formats for parsing numbers from various
programming, markup, and data languages.

- [`STANDARD`]: Standard number format. This is identical to the Rust string
  format.
- [`RUST_LITERAL`]: Number format for a [`Rust`] literal floating-point number.
- [`RUST_STRING`]: Number format to parse a [`Rust`] float from string.
- [`PYTHON_LITERAL`]: Number format for a [`Python`] literal floating-point number.
- [`PYTHON_STRING`]: Number format to parse a [`Python`] float from string.
- [`PYTHON3_LITERAL`]: Number format for a [`Python3`] literal floating-point number.
- [`PYTHON3_STRING`]: Number format to parse a [`Python3`] float from string.
- [`PYTHON36_LITERAL`]: Number format for a [`Python3.6`] or higher literal floating-point number.
- [`PYTHON35_LITERAL`]: Number format for a [`Python3.5`] or lower literal floating-point number.
- [`PYTHON2_LITERAL`]: Number format for a [`Python2`] literal floating-point number.
- [`PYTHON2_STRING`]: Number format to parse a [`Python2`] float from string.
- [`CXX_LITERAL`]: Number format for a [`C++`] literal floating-point number.
- [`CXX_STRING`]: Number format to parse a [`C++`] float from string.
- [`CXX_HEX_LITERAL`]: Number format for a [`C++`] literal hexadecimal floating-point number.
- [`CXX_HEX_STRING`]: Number format to parse a [`C++`] hexadecimal float from string.
- [`CXX20_LITERAL`]: Number format for a [`C++20`] literal floating-point number.
- [`CXX20_STRING`]: Number format for a [`C++20`] string floating-point number.
- [`CXX20_HEX_LITERAL`]: Number format for a [`C++20`] literal hexadecimal floating-point number.
- [`CXX20_HEX_STRING`]: Number format for a [`C++20`] string hexadecimal floating-point number.
- [`CXX17_LITERAL`]: Number format for a [`C++17`] literal floating-point number.
- [`CXX17_STRING`]: Number format for a [`C++17`] string floating-point number.
- [`CXX17_HEX_LITERAL`]: Number format for a [`C++17`] literal hexadecimal floating-point number.
- [`CXX17_HEX_STRING`]: Number format for a [`C++17`] string hexadecimal floating-point number.
- [`CXX14_LITERAL`]: Number format for a [`C++14`] literal floating-point number.
- [`CXX14_STRING`]: Number format for a [`C++14`] string floating-point number.
- [`CXX14_HEX_STRING`]: Number format for a [`C++14`] string hexadecimal floating-point number.
- [`CXX11_LITERAL`]: Number format for a [`C++11`] literal floating-point number.
- [`CXX11_STRING`]: Number format for a [`C++11`] string floating-point number.
- [`CXX11_HEX_STRING`]: Number format for a [`C++11`] string hexadecimal floating-point number.
- [`CXX03_LITERAL`]: Number format for a [`C++03`] literal floating-point number.
- [`CXX03_STRING`]: Number format for a [`C++03`] string floating-point number.
- [`CXX98_LITERAL`]: Number format for a [`C++98`] literal floating-point number.
- [`CXX98_STRING`]: Number format for a [`C++98`] string floating-point number.
- [`C_LITERAL`]: Number format for a [`C`] literal floating-point number.
- [`C_STRING`]: Number format for a [`C`] string floating-point number.
- [`C_HEX_LITERAL`]: Number format for a [`C`] literal hexadecimal floating-point number.
- [`C_HEX_STRING`]: Number format for a [`C`] string hexadecimal floating-point number.
- [`C18_LITERAL`]: Number format for a [`C18`] literal floating-point number.
- [`C18_STRING`]: Number format for a [`C18`] string floating-point number.
- [`C18_HEX_LITERAL`]: Number format for a [`C18`] literal hexadecimal floating-point number.
- [`C18_HEX_STRING`]: Number format for a [`C18`] string hexadecimal floating-point number.
- [`C11_LITERAL`]: Number format for a [`C11`] literal floating-point number.
- [`C11_STRING`]: Number format for a [`C11`] string floating-point number.
- [`C11_HEX_LITERAL`]: Number format for a [`C11`] literal hexadecimal floating-point number.
- [`C11_HEX_STRING`]: Number format for a [`C11`] string hexadecimal floating-point number.
- [`C99_LITERAL`]: Number format for a [`C99`] literal floating-point number.
- [`C99_STRING`]: Number format for a [`C99`] string floating-point number.
- [`C99_HEX_LITERAL`]: Number format for a [`C99`] literal hexadecimal floating-point number.
- [`C99_HEX_STRING`]: Number format for a [`C99`] string hexadecimal floating-point number.
- [`C90_LITERAL`]: Number format for a [`C90`] literal floating-point number.
- [`C90_STRING`]: Number format for a [`C90`] string floating-point number.
- [`C90_HEX_STRING`]: Number format for a [`C90`] string hexadecimal floating-point number.
- [`C89_LITERAL`]: Number format for a [`C89`] literal floating-point number.
- [`C89_STRING`]: Number format for a [`C89`] string floating-point number.
- [`C89_HEX_STRING`]: Number format for a [`C89`] string hexadecimal floating-point number.
- [`RUBY_LITERAL`]: Number format for a [`Ruby`] literal floating-point number.
- [`RUBY_OCTAL_LITERAL`]: Number format for an octal [`Ruby`] literal floating-point number.
- [`RUBY_STRING`]: Number format to parse a [`Ruby`] float from string.
- [`SWIFT_LITERAL`]: Number format for a [`Swift`] literal floating-point number.
- [`SWIFT_STRING`]: Number format to parse a [`Swift`] float from string.
- [`GO_LITERAL`]: Number format for a [`Golang`] literal floating-point number.
- [`GO_STRING`]: Number format to parse a [`Golang`] float from string.
- [`HASKELL_LITERAL`]: Number format for a [`Haskell`] literal floating-point number.
- [`HASKELL_STRING`]: Number format to parse a [`Haskell`] float from string.
- [`JAVASCRIPT_LITERAL`]: Number format for a [`Javascript`] literal floating-point number.
- [`JAVASCRIPT_STRING`]: Number format to parse a [`Javascript`] float from string.
- [`PERL_LITERAL`]: Number format for a [`Perl`] literal floating-point number.
- [`PERL_STRING`]: Number format to parse a [`Perl`] float from string.
- [`PHP_LITERAL`]: Number format for a [`PHP`] literal floating-point number.
- [`PHP_STRING`]: Number format to parse a [`PHP`] float from string.
- [`JAVA_LITERAL`]: Number format for a [`Java`] literal floating-point number.
- [`JAVA_STRING`]: Number format to parse a [`Java`] float from string.
- [`R_LITERAL`]: Number format for an [`R`] literal floating-point number.
- [`R_STRING`]: Number format to parse an [`R`] float from string.
- [`KOTLIN_LITERAL`]: Number format for a [`Kotlin`] literal floating-point number.
- [`KOTLIN_STRING`]: Number format to parse a [`Kotlin`] float from string.
- [`JULIA_LITERAL`]: Number format for a [`Julia`] literal floating-point number.
- [`JULIA_STRING`]: Number format to parse a [`Julia`] float from string.
- [`JULIA_HEX_LITERAL`]: Number format for a [`Julia`] literal floating-point number.
- [`JULIA_HEX_STRING`]: Number format to parse a [`Julia`] float from string.
- [`CSHARP_LITERAL`]: Number format for a [`C#`] literal floating-point number.
- [`CSHARP_STRING`]: Number format to parse a [`C#`] float from string.
- [`CSHARP7_LITERAL`]: Number format for a [`C#7`] literal floating-point number.
- [`CSHARP7_STRING`]: Number format to parse a [`C#7`] float from string.
- [`CSHARP6_LITERAL`]: Number format for a [`C#6`] literal floating-point number.
- [`CSHARP6_STRING`]: Number format to parse a [`C#6`] float from string.
- [`CSHARP5_LITERAL`]: Number format for a [`C#5`] literal floating-point number.
- [`CSHARP5_STRING`]: Number format to parse a [`C#5`] float from string.
- [`CSHARP4_LITERAL`]: Number format for a [`C#4`] literal floating-point number.
- [`CSHARP4_STRING`]: Number format to parse a [`C#4`] float from string.
- [`CSHARP3_LITERAL`]: Number format for a [`C#3`] literal floating-point number.
- [`CSHARP3_STRING`]: Number format to parse a [`C#3`] float from string.
- [`CSHARP2_LITERAL`]: Number format for a [`C#2`] literal floating-point number.
- [`CSHARP2_STRING`]: Number format to parse a [`C#2`] float from string.
- [`CSHARP1_LITERAL`]: Number format for a [`C#1`] literal floating-point number.
- [`CSHARP1_STRING`]: Number format to parse a [`C#1`] float from string.
- [`KAWA_LITERAL`]: Number format for a [`Kawa`] literal floating-point number.
- [`KAWA_STRING`]: Number format to parse a [`Kawa`] float from string.
- [`GAMBITC_LITERAL`]: Number format for a [`Gambit-C`] literal floating-point number.
- [`GAMBITC_STRING`]: Number format to parse a [`Gambit-C`] float from string.
- [`GUILE_LITERAL`]: Number format for a [`Guile`] literal floating-point number.
- [`GUILE_STRING`]: Number format to parse a [`Guile`] float from string.
- [`CLOJURE_LITERAL`]: Number format for a [`Clojure`] literal floating-point number.
- [`CLOJURE_STRING`]: Number format to parse a [`Clojure`] float from string.
- [`ERLANG_LITERAL`]: Number format for an [`Erlang`] literal floating-point number.
- [`ERLANG_STRING`]: Number format to parse an [`Erlang`] float from string.
- [`ELM_LITERAL`]: Number format for an [`Elm`] literal floating-point number.
- [`ELM_STRING`]: Number format to parse an [`Elm`] float from string.
- [`SCALA_LITERAL`]: Number format for a [`Scala`] literal floating-point number.
- [`SCALA_STRING`]: Number format to parse a [`Scala`] float from string.
- [`ELIXIR_LITERAL`]: Number format for an [`Elixir`] literal floating-point number.
- [`ELIXIR_STRING`]: Number format to parse an [`Elixir`] float from string.
- [`FORTRAN_LITERAL`]: Number format for a [`FORTRAN`] literal floating-point number.
- [`FORTRAN_STRING`]: Number format to parse a [`FORTRAN`] float from string.
- [`D_LITERAL`]: Number format for a [`D`] literal floating-point number.
- [`D_STRING`]: Number format to parse a [`D`] float from string.
- [`COFFEESCRIPT_LITERAL`]: Number format for a [`Coffeescript`] literal floating-point number.
- [`COFFEESCRIPT_STRING`]: Number format to parse a [`Coffeescript`] float from string.
- [`COBOL_LITERAL`]: Number format for a [`Cobol`] literal floating-point number.
- [`COBOL_STRING`]: Number format to parse a [`Cobol`] float from string.
- [`FSHARP_LITERAL`]: Number format for a [`F#`] literal floating-point number.
- [`FSHARP_STRING`]: Number format to parse a [`F#`] float from string.
- [`VB_LITERAL`]: Number format for a [`Visual Basic`] literal floating-point number.
- [`VB_STRING`]: Number format to parse a [`Visual Basic`] float from string.
- [`OCAML_LITERAL`]: Number format for an [`OCaml`] literal floating-point number.
- [`OCAML_STRING`]: Number format to parse an [`OCaml`] float from string.
- [`OBJECTIVEC_LITERAL`]: Number format for an [`Objective-C`] literal floating-point number.
- [`OBJECTIVEC_STRING`]: Number format to parse an [`Objective-C`] float from string.
- [`REASONML_LITERAL`]: Number format for a [`ReasonML`] literal floating-point number.
- [`REASONML_STRING`]: Number format to parse a [`ReasonML`] float from string.
- [`OCTAVE_LITERAL`]: Number format for an [`Octave`] literal floating-point number.
- [`OCTAVE_STRING`]: Number format to parse an [`Octave`] float from string.
- [`MATLAB_LITERAL`]: Number format for an [`Matlab`] literal floating-point number.
- [`MATLAB_STRING`]: Number format to parse an [`Matlab`] float from string.
- [`ZIG_LITERAL`]: Number format for a [`Zig`] literal floating-point number.
- [`ZIG_STRING`]: Number format to parse a [`Zig`] float from string.
- [`SAGE_LITERAL`]: Number format for a [`Sage`] literal floating-point number.
- [`SAGE_STRING`]: Number format to parse a [`Sage`] float from string.
- [`JSON`]: Number format for a [`JSON`][`JSON-REF`] literal floating-point number.
- [`TOML`]: Number format for a [`TOML`][`TOML-REF`] literal floating-point number.
- [`YAML`]: Number format for a [`YAML`][`YAML-REF`] literal floating-point number.
- [`XML`]: Number format for an [`XML`][`XML-REF`] literal floating-point number.
- [`SQLITE`]: Number format for a [`SQLite`] literal floating-point number.
- [`POSTGRESQL`]: Number format for a [`PostgreSQL`] literal floating-point number.
- [`MYSQL`]: Number format for a [`MySQL`] literal floating-point number.
- [`MONGODB`]: Number format for a [`MongoDB`] literal floating-point number.

[`FromLexicalWithOptions`]: crate::from_lexical_with_options
[`ToLexicalWithOptions`]: crate::to_lexical_with_options

# Low-Level Schema

This describes how to directly get and set flags from the [`NumberFormat`]
packed struct. It is not recommended to use these directly, but for example,
the following can be done:

```rust
# #[cfg(feature = "format")] {
use lexical_util::format;

assert_eq!(
    format::NumberFormatBuilder::new()
        .required_integer_digits(true)
        .build_strict(),
    format::STANDARD | format::REQUIRED_INTEGER_DIGITS
);
# }
```

## Syntax Flags

Bitflags to get and set syntax flags for the format packed struct.

- [`REQUIRED_INTEGER_DIGITS`]: If digits are required before the decimal
  point.
- [`REQUIRED_FRACTION_DIGITS`]: If digits are required after the decimal
  point.
- [`REQUIRED_EXPONENT_DIGITS`]: If digits are required after the exponent
  character.
- [`REQUIRED_MANTISSA_DIGITS`]: If significant digits are required.
- [`REQUIRED_DIGITS`]: If at least 1 digit in the number is required.
- [`NO_POSITIVE_MANTISSA_SIGN`]: If a positive sign before the mantissa is
  not allowed.
- [`REQUIRED_MANTISSA_SIGN`]: If a sign symbol before the mantissa is
  required.
- [`NO_EXPONENT_NOTATION`]: If exponent notation is not allowed.
- [`NO_POSITIVE_EXPONENT_SIGN`]: If a positive sign before the exponent is
  not allowed.
- [`REQUIRED_EXPONENT_SIGN`]: If a sign symbol before the exponent is
  required.
- [`NO_EXPONENT_WITHOUT_FRACTION`]: If an exponent without fraction is not
  allowed.
- [`NO_SPECIAL`]: If special (non-finite) values are not allowed.
- [`CASE_SENSITIVE_SPECIAL`]: If special (non-finite) values are
  case-sensitive.
- [`NO_INTEGER_LEADING_ZEROS`]: If leading zeros before an integer are not
  allowed.
- [`NO_FLOAT_LEADING_ZEROS`]: If leading zeros before a float are not
  allowed.
- [`REQUIRED_EXPONENT_NOTATION`]: If exponent notation is required.
- [`CASE_SENSITIVE_EXPONENT`]: If exponent characters are case-sensitive.
- [`CASE_SENSITIVE_BASE_PREFIX`]: If base prefixes are case-sensitive.
- [`CASE_SENSITIVE_BASE_SUFFIX`]: If base suffixes are case-sensitive.

[`REQUIRED_INTEGER_DIGITS`]: NumberFormat::REQUIRED_INTEGER_DIGITS
[`REQUIRED_FRACTION_DIGITS`]: NumberFormat::REQUIRED_FRACTION_DIGITS
[`REQUIRED_EXPONENT_DIGITS`]: NumberFormat::REQUIRED_EXPONENT_DIGITS
[`REQUIRED_MANTISSA_DIGITS`]: NumberFormat::REQUIRED_MANTISSA_DIGITS
[`REQUIRED_DIGITS`]: NumberFormat::REQUIRED_DIGITS
[`NO_POSITIVE_MANTISSA_SIGN`]: NumberFormat::NO_POSITIVE_MANTISSA_SIGN
[`REQUIRED_MANTISSA_SIGN`]: NumberFormat::REQUIRED_MANTISSA_SIGN
[`NO_EXPONENT_NOTATION`]: NumberFormat::NO_EXPONENT_NOTATION
[`NO_POSITIVE_EXPONENT_SIGN`]: NumberFormat::NO_POSITIVE_EXPONENT_SIGN
[`REQUIRED_EXPONENT_SIGN`]: NumberFormat::REQUIRED_EXPONENT_SIGN
[`NO_EXPONENT_WITHOUT_FRACTION`]: NumberFormat::NO_EXPONENT_WITHOUT_FRACTION
[`NO_SPECIAL`]: NumberFormat::NO_SPECIAL
[`CASE_SENSITIVE_SPECIAL`]: NumberFormat::CASE_SENSITIVE_SPECIAL
[`NO_INTEGER_LEADING_ZEROS`]: NumberFormat::NO_INTEGER_LEADING_ZEROS
[`NO_FLOAT_LEADING_ZEROS`]: NumberFormat::NO_FLOAT_LEADING_ZEROS
[`REQUIRED_EXPONENT_NOTATION`]: NumberFormat::REQUIRED_EXPONENT_NOTATION
[`CASE_SENSITIVE_EXPONENT`]: NumberFormat::CASE_SENSITIVE_EXPONENT
[`CASE_SENSITIVE_BASE_PREFIX`]: NumberFormat::CASE_SENSITIVE_BASE_PREFIX
[`CASE_SENSITIVE_BASE_SUFFIX`]: NumberFormat::CASE_SENSITIVE_BASE_SUFFIX

## Digit Separator Flags

Bitflags to get and set digit separators flags for the format
packed struct.

- [`INTEGER_INTERNAL_DIGIT_SEPARATOR`]: If digit separators are allowed
  between integer digits.
- [`FRACTION_INTERNAL_DIGIT_SEPARATOR`]: If digit separators are allowed
  between fraction digits.
- [`EXPONENT_INTERNAL_DIGIT_SEPARATOR`]: If digit separators are allowed
  between exponent digits.
- [`INTEGER_LEADING_DIGIT_SEPARATOR`]: If a digit separator is allowed
  before any integer digits.
- [`FRACTION_LEADING_DIGIT_SEPARATOR`]: If a digit separator is allowed
  before any integer digits.
- [`EXPONENT_LEADING_DIGIT_SEPARATOR`]: If a digit separator is allowed
  before any exponent digits.
- [`INTEGER_TRAILING_DIGIT_SEPARATOR`]: If a digit separator is allowed
  after any integer digits.
- [`FRACTION_TRAILING_DIGIT_SEPARATOR`]: If a digit separator is allowed
  after any fraction digits.
- [`EXPONENT_TRAILING_DIGIT_SEPARATOR`]: If a digit separator is allowed
  after any exponent digits.
- [`INTEGER_CONSECUTIVE_DIGIT_SEPARATOR`]: If multiple consecutive integer
  digit separators are allowed.
- [`FRACTION_CONSECUTIVE_DIGIT_SEPARATOR`]: If multiple consecutive fraction
  digit separators are allowed.
- [`EXPONENT_CONSECUTIVE_DIGIT_SEPARATOR`]: If multiple consecutive exponent
  digit separators are allowed.
- [`INTERNAL_DIGIT_SEPARATOR`]: If digit separators are allowed between
  digits.
- [`LEADING_DIGIT_SEPARATOR`]: Get if a digit separator is allowed before
  any digits.
- [`TRAILING_DIGIT_SEPARATOR`]: If a digit separator is allowed after any
  digits.
- [`CONSECUTIVE_DIGIT_SEPARATOR`]: If multiple consecutive digit separators
  are allowed.
- [`SPECIAL_DIGIT_SEPARATOR`]: If any digit separators are allowed in
  special (non-finite) values.

[`INTEGER_INTERNAL_DIGIT_SEPARATOR`]: NumberFormat::INTEGER_INTERNAL_DIGIT_SEPARATOR
[`FRACTION_INTERNAL_DIGIT_SEPARATOR`]: NumberFormat::FRACTION_INTERNAL_DIGIT_SEPARATOR
[`EXPONENT_INTERNAL_DIGIT_SEPARATOR`]: NumberFormat::EXPONENT_INTERNAL_DIGIT_SEPARATOR
[`INTEGER_LEADING_DIGIT_SEPARATOR`]: NumberFormat::INTEGER_LEADING_DIGIT_SEPARATOR
[`FRACTION_LEADING_DIGIT_SEPARATOR`]: NumberFormat::FRACTION_LEADING_DIGIT_SEPARATOR
[`EXPONENT_LEADING_DIGIT_SEPARATOR`]: NumberFormat::EXPONENT_LEADING_DIGIT_SEPARATOR
[`INTEGER_TRAILING_DIGIT_SEPARATOR`]: NumberFormat::INTEGER_TRAILING_DIGIT_SEPARATOR
[`FRACTION_TRAILING_DIGIT_SEPARATOR`]: NumberFormat::FRACTION_TRAILING_DIGIT_SEPARATOR
[`EXPONENT_TRAILING_DIGIT_SEPARATOR`]: NumberFormat::EXPONENT_TRAILING_DIGIT_SEPARATOR
[`INTEGER_CONSECUTIVE_DIGIT_SEPARATOR`]: NumberFormat::INTEGER_CONSECUTIVE_DIGIT_SEPARATOR
[`FRACTION_CONSECUTIVE_DIGIT_SEPARATOR`]: NumberFormat::FRACTION_CONSECUTIVE_DIGIT_SEPARATOR
[`EXPONENT_CONSECUTIVE_DIGIT_SEPARATOR`]: NumberFormat::EXPONENT_CONSECUTIVE_DIGIT_SEPARATOR
[`INTERNAL_DIGIT_SEPARATOR`]: NumberFormat::INTERNAL_DIGIT_SEPARATOR
[`LEADING_DIGIT_SEPARATOR`]: NumberFormat::LEADING_DIGIT_SEPARATOR
[`TRAILING_DIGIT_SEPARATOR`]: NumberFormat::TRAILING_DIGIT_SEPARATOR
[`CONSECUTIVE_DIGIT_SEPARATOR`]: NumberFormat::CONSECUTIVE_DIGIT_SEPARATOR
[`SPECIAL_DIGIT_SEPARATOR`]: NumberFormat::SPECIAL_DIGIT_SEPARATOR

## Character Shifts and Masks

Bitmasks and bit shifts to get and set control characters for the format
packed struct.

- [`DIGIT_SEPARATOR_SHIFT`]: Shift to convert to and from a digit separator
  as a `u8`.
- [`DIGIT_SEPARATOR`]: Mask to extract the digit separator character.
- [`BASE_PREFIX_SHIFT`]: Shift to convert to and from a base prefix as a
  `u8`.
- [`BASE_PREFIX`]: Mask to extract the base prefix character.
- [`BASE_SUFFIX_SHIFT`]: Shift to convert to and from a base suffix as a
  `u8`.
- [`BASE_SUFFIX`]: Mask to extract the base suffix character.
- [`MANTISSA_RADIX_SHIFT`]: Shift to convert to and from a mantissa radix as
  a `u32`.
- [`MANTISSA_RADIX`]: Mask to extract the mantissa radix: the radix for the
  significant digits.
- [`RADIX_SHIFT`]: Alias for [`MANTISSA_RADIX_SHIFT`].
- [`RADIX`]: Alias for [`MANTISSA_RADIX`].
- [`EXPONENT_BASE_SHIFT`]: Shift to convert to and from an exponent base as
  a `u32`.
- [`EXPONENT_BASE`]: Mask to extract the exponent base: the base the
  exponent is raised to.
- [`EXPONENT_RADIX_SHIFT`]: Shift to convert to and from an exponent radix
  as a `u32`.
- [`EXPONENT_RADIX`]: Mask to extract the exponent radix: the radix for the
  exponent digits.

[`DIGIT_SEPARATOR_SHIFT`]: DIGIT_SEPARATOR_SHIFT
[`DIGIT_SEPARATOR`]: NumberFormat::DIGIT_SEPARATOR
[`BASE_PREFIX_SHIFT`]: BASE_PREFIX_SHIFT
[`BASE_PREFIX`]: NumberFormat::BASE_PREFIX
[`BASE_SUFFIX_SHIFT`]: BASE_SUFFIX_SHIFT
[`BASE_SUFFIX`]: NumberFormat::BASE_SUFFIX
[`MANTISSA_RADIX_SHIFT`]: MANTISSA_RADIX_SHIFT
[`MANTISSA_RADIX`]: NumberFormat::MANTISSA_RADIX
[`RADIX_SHIFT`]: RADIX_SHIFT
[`RADIX`]: NumberFormat::RADIX
[`EXPONENT_BASE_SHIFT`]: EXPONENT_BASE_SHIFT
[`EXPONENT_BASE`]: NumberFormat::EXPONENT_BASE
[`EXPONENT_RADIX_SHIFT`]: EXPONENT_RADIX_SHIFT
[`EXPONENT_RADIX`]: crate::NumberFormat::EXPONENT_RADIX

## Character Functions

Functions to get control characters from the format packed struct.

- [`digit_separator`]: Extract the digit separator from the format packed
  struct.
- [`base_prefix`]: Extract the base prefix character from the format packed
  struct.
- [`base_suffix`]: Extract the base suffix character from the format packed
  struct.
- [`mantissa_radix`]: Extract the mantissa radix from the format packed
  struct.
- [`exponent_base`]: Extract the exponent base from the format packed
  struct.
- [`exponent_radix`]: Extract the exponent radix from the format packed
  struct.

## Validators

Functions to validate control characters for the format packed struct.

- [`is_valid_exponent_flags`]: Determine if the provided exponent flags are
  valid.
- [`is_valid_digit_separator`]: Determine if the digit separator is valid.
- [`is_valid_base_prefix`]: Determine if the base prefix character is valid.
- [`is_valid_base_suffix`]: Determine if the base suffix character is valid.
- [`is_valid_punctuation`]: Determine if all of the "punctuation" characters
  are valid.
- [`is_valid_radix`]: Determine if the radix is valid.

<!-- References -->
[`Rust`]: https://www.rust-lang.org/
[`Python`]: https://www.python.org/
[`Python3`]: https://www.python.org/
[`Python3.6`]: https://www.python.org/downloads/release/python-360/
[`Python3.5`]: https://www.python.org/downloads/release/python-350/
[`Python2`]: https://www.python.org/downloads/release/python-270/
[`C++`]: https://en.cppreference.com/w/
[`C++20`]: https://en.cppreference.com/w/cpp/20
[`C++17`]: https://en.cppreference.com/w/cpp/17
[`C++14`]: https://en.cppreference.com/w/cpp/14
[`C++11`]: https://en.cppreference.com/w/cpp/11
[`C++03`]: https://en.wikipedia.org/wiki/C%2B%2B03
[`C++98`]: https://en.cppreference.com/w/
[`C`]: https://en.cppreference.com/w/c
[`C18`]: https://en.cppreference.com/w/c/17
[`C11`]: https://en.cppreference.com/w/c/11
[`C99`]: https://en.cppreference.com/w/c/99
[`C90`]: https://en.cppreference.com/w/c
[`C89`]: https://en.cppreference.com/w/c
[`Ruby`]: https://www.ruby-lang.org/en/
[`Swift`]: https://developer.apple.com/swift/
[`Golang`]: https://go.dev/
[`Haskell`]: https://www.haskell.org/
[`Javascript`]: https://developer.mozilla.org/en-US/docs/Web/JavaScript
[`Perl`]: https://www.perl.org/
[`PHP`]: https://www.php.net/
[`Java`]: https://www.java.com/en/
[`R`]: https://www.r-project.org/
[`Kotlin`]: https://kotlinlang.org/
[`Julia`]: https://julialang.org/
[`C#`]: https://learn.microsoft.com/en-us/dotnet/csharp/
[`C#7`]: https://learn.microsoft.com/en-us/dotnet/csharp/whats-new/csharp-version-history#c-version-73
[`C#6`]: https://learn.microsoft.com/en-us/dotnet/csharp/whats-new/csharp-version-history#c-version-60
[`C#5`]: https://learn.microsoft.com/en-us/dotnet/csharp/whats-new/csharp-version-history#c-version-50
[`C#4`]: https://learn.microsoft.com/en-us/dotnet/csharp/whats-new/csharp-version-history#c-version-40
[`C#3`]: https://learn.microsoft.com/en-us/dotnet/csharp/whats-new/csharp-version-history#c-version-30
[`C#2`]: https://learn.microsoft.com/en-us/dotnet/csharp/whats-new/csharp-version-history#c-version-20
[`C#1`]: https://learn.microsoft.com/en-us/dotnet/csharp/whats-new/csharp-version-history#c-version-12-1
[`Kawa`]: https://www.gnu.org/software/kawa/
[`Gambit-C`]: https://gambitscheme.org/
[`Guile`]: https://www.gnu.org/software/guile/
[`Clojure`]: https://clojure.org/
[`Erlang`]: https://www.erlang.org/
[`Elm`]: https://elm-lang.org/
[`Scala`]: https://www.scala-lang.org/
[`Elixir`]: https://elixir-lang.org/
[`FORTRAN`]: https://fortran-lang.org/
[`D`]: https://dlang.org/
[`Coffeescript`]: https://coffeescript.org/
[`Cobol`]: https://www.ibm.com/think/topics/cobol
[`F#`]: https://fsharp.org/
[`Visual Basic`]: https://learn.microsoft.com/en-us/dotnet/visual-basic/
[`OCaml`]: https://ocaml.org/
[`Objective-C`]: https://en.wikipedia.org/wiki/Objective-C
[`ReasonML`]: https://reasonml.github.io/
[`Octave`]: https://octave.org/
[`Matlab`]: https://www.mathworks.com/products/matlab.html
[`Zig`]: https://ziglang.org/
[`Sage`]: https://www.sagemath.org/
[`JSON-REF`]: https://www.json.org/json-en.html
[`TOML-REF`]: https://toml.io/en/
[`YAML-REF`]: https://yaml.org/
[`XML-REF`]: https://en.wikipedia.org/wiki/XML
[`SQLite`]: https://www.sqlite.org/
[`PostgreSQL`]: https://www.postgresql.org/
[`MySQL`]: https://www.mysql.com/
[`MongoDB`]: https://www.mongodb.com/



## lexical_util::from_lexical

*Declarative Macro*

Define the [`FromLexical`] trait.

* `name`: The name of the crate calling the function.
* `value`: A numerical value to use for the example.
* `t`: The type of the number for the example.
* `len`: The length of the string form of `value`.

# Examples

```rust,ignore
from_lexical!("lexical_core", 1234, u64, 4);
```

[`FromLexical`]: https://docs.rs/lexical-core/latest/lexical_core/trait.FromLexical.html

```rust
macro_rules! from_lexical {
    ($name:literal, $value:literal, $t:ty, $len:literal $(, #[$attr:meta])? $(,)?) => { ... };
}
```



## lexical_util::from_lexical_with_options

*Declarative Macro*

Define the [`FromLexicalWithOptions`] trait.

* `name`: The name of the crate calling the function.
* `value`: A numerical value to use for the example.
* `t`: The type of the number for the example.
* `len`: The length of the string form of `value`.
* `ops_t`: The options type.

# Examples

```rust,ignore
from_lexical_with_options!("lexical_core", 1234, u64, 4, ParseIntegerOptions);
```

[`FromLexicalWithOptions`]: https://docs.rs/lexical-core/latest/lexical_core/trait.FromLexicalWithOptions.html

```rust
macro_rules! from_lexical_with_options {
    ($name:literal, $value:literal, $t:ty, $len:literal, $ops_t:ty $(, #[$attr:meta])? $(,)?) => { ... };
}
```



## Module: iterator

Specialized iterator traits.

The traits are for iterables containing bytes, and provide optimizations
which then can be used for contiguous or non-contiguous iterables,
including containers or iterators of any kind.



## Module: mul

Fast multiplication routines.



## Module: num

Utilities for Rust numbers.

These traits define useful properties, methods, associated
types, and trait bounds, and conversions for working with
numbers in generic code.



## Module: options

Shared traits for the options API.

The following constants have the following signifiers:

- `${X}_LITERAL`: Applies to all literal values for that language (for
  example, [`RUST_LITERAL`]).
- `${X}_STRING`: Applies to all string values for that language (for
  example, [`ERLANG_STRING`]).
- `${X}`: Applies to all values for that language (for example, [`KAWA`]).
- `${X}_(NAN|INF|INFINITY)`: Applies to only a single special value (for
  example, [`PHP_LITERAL_NAN`], [`PHP_LITERAL_INF`], and
  [`PHP_LITERAL_INFINITY`]).

If it's not defined, all values are the default. The default options
are:
- NaN: (`*_NAN`): `NaN`
- Short infinity: (`*_INF`): `Inf` (including `+Inf` and `-Inf`)
- Long infinity: (`*_INFINITY`): `Infinity` (including `+Infinity` and
  `-Infinity`)



## Module: result

Result type for numeric parsing functions.



## Module: step

The maximum digits that can be held in a u64 for a given radix without
overflowing.

This is useful for 128-bit division and operations, since it can
reduces the number of inefficient, non-native operations.

# Generation

See [`etc/step.py`] for the script to generate the divisors and the
constants, and the division algorithm.

[`etc/step.py`]: https://github.com/Alexhuszagh/rust-lexical/blob/main/lexical-util/etc/step.py



## lexical_util::to_lexical

*Declarative Macro*

Define the [`ToLexical`] trait.

* `name`: The name of the crate calling the function.
* `value`: A numerical value to use for the example.
* `t`: The type of the number for the example.

# Examples

```rust,ignore
to_lexical!("lexical_core", 1234, u64);
```

[`ToLexical`]: https://docs.rs/lexical-core/latest/lexical_core/trait.ToLexical.html

```rust
macro_rules! to_lexical {
    ($name:literal, $value:literal, $t:ty $(, #[$attr:meta])? $(,)?) => { ... };
}
```



## lexical_util::to_lexical_with_options

*Declarative Macro*

Define the [`ToLexicalWithOptions`] trait.

* `name`: The name of the crate calling the function.
* `value`: A numerical value to use for the example.
* `t`: The type of the number for the example.
* `ops_t`: The options type.

# Examples

```rust,ignore
to_lexical_with_options!("lexical_core", 1234, u64, WriteIntegerOptions);
```

[`ToLexicalWithOptions`]: https://docs.rs/lexical-core/latest/lexical_core/trait.ToLexicalWithOptions.html

```rust
macro_rules! to_lexical_with_options {
    ($name:literal, $value:literal, $t:ty, $ops_t:ty $(, #[$attr:meta])? $(,)?) => { ... };
}
```



