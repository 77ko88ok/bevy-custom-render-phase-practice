**lexical_write_float > options**

# Module: options

## Contents

**Structs**

- [`Options`](#options) - Options to customize writing floats.
- [`OptionsBuilder`](#optionsbuilder) - Builder for [`Options`].

**Enums**

- [`RoundMode`](#roundmode) - Enumeration for how to round floats with precision control.

**Constants**

- [`CARAT_EXPONENT`](#carat_exponent) - Numerical format where `^` is used as the exponent notation character.
- [`CLOJURE_LITERAL`](#clojure_literal) - Number format for a [`Clojure`] literal floating-point number.
- [`CLOJURE_STRING`](#clojure_string) - Number format to parse a [`Clojure`] float from string.
- [`COBOL_LITERAL`](#cobol_literal) - Number format for a [`COBOL`] literal floating-point number.
- [`COBOL_STRING`](#cobol_string) - Number format to parse a [`COBOL`] float from string.
- [`COFFEESCRIPT_LITERAL`](#coffeescript_literal) - Number format for a [`Coffeescript`] literal floating-point number.
- [`COFFEESCRIPT_STRING`](#coffeescript_string) - Number format to parse a [`Coffeescript`] float from string.
- [`CSHARP_LITERAL`](#csharp_literal) - Number format for a [`C#`] literal floating-point number.
- [`CSHARP_STRING`](#csharp_string) - Number format to parse a [`C#`] float from string.
- [`CXX_LITERAL`](#cxx_literal) - Number format for a [`C++`] literal floating-point number.
- [`C_LITERAL`](#c_literal) - Number format for a [`C`] literal floating-point number.
- [`DECIMAL_COMMA`](#decimal_comma) - Numerical format with a decimal comma.
- [`D_LITERAL`](#d_literal) - Number format for a [`D`] literal floating-point number.
- [`ELIXIR_LITERAL`](#elixir_literal) - Number format for an [`Elixir`] literal floating-point number.
- [`ELIXIR_STRING`](#elixir_string) - Number format to parse an [`Elixir`] float from string.
- [`ELM_LITERAL`](#elm_literal) - Number format for an [`Elm`] literal floating-point number.
- [`ELM_STRING`](#elm_string) - Number format to parse an [`Elm`] float from string.
- [`ERLANG_LITERAL`](#erlang_literal) - Number format for an [`Erlang`] literal floating-point number.
- [`ERLANG_STRING`](#erlang_string) - Number format to parse an [`Erlang`] float from string.
- [`FORTRAN_LITERAL`](#fortran_literal) - Number format for a [`FORTRAN`] literal floating-point number.
- [`FSHARP_LITERAL`](#fsharp_literal) - Number format for an [`F#`] literal floating-point number.
- [`GAMBITC_LITERAL`](#gambitc_literal) - Number format for a [`Gambit-C`] literal floating-point number.
- [`GAMBITC_STRING`](#gambitc_string) - Number format to parse a [`Gambit-C`] float from string.
- [`GO_LITERAL`](#go_literal) - Number format for a [`Golang`] literal floating-point number.
- [`GUILE_LITERAL`](#guile_literal) - Number format for a [`Guile`] literal floating-point number.
- [`GUILE_STRING`](#guile_string) - Number format to parse a [`Guile`] float from string.
- [`HASKELL_LITERAL`](#haskell_literal) - Number format for a [`Haskell`] literal floating-point number.
- [`HASKELL_STRING`](#haskell_string) - Number format to parse a [`Haskell`] float from string.
- [`HEX_FLOAT`](#hex_float) - Numerical format for hexadecimal floats, which use a `p` exponent.
- [`JAVASCRIPT_LITERAL`](#javascript_literal) - Number format for a [`Javascript`] literal floating-point number.
- [`JAVASCRIPT_STRING`](#javascript_string) - Number format to parse a [`Javascript`] float from string.
- [`JAVA_LITERAL`](#java_literal) - Number format for a [`Java`] literal floating-point number.
- [`JAVA_STRING`](#java_string) - Number format to parse a [`Java`] float from string.
- [`JSON`](#json) - Number format for a [`JSON`][`JSON-REF`] literal floating-point number.
- [`JULIA_LITERAL`](#julia_literal) - Number format for a [`Julia`] literal floating-point number.
- [`KAWA_LITERAL`](#kawa_literal) - Number format for a [`Kawa`] literal floating-point number.
- [`KAWA_STRING`](#kawa_string) - Number format to parse a [`Kawa`] float from string.
- [`KOTLIN_LITERAL`](#kotlin_literal) - Number format for a [`Kotlin`] literal floating-point number.
- [`KOTLIN_STRING`](#kotlin_string) - Number format to parse a [`Kotlin`] float from string.
- [`MATLAB_LITERAL`](#matlab_literal) - Number format for a [`MATLAB`] literal floating-point number.
- [`MAX_SPECIAL_STRING_LENGTH`](#max_special_string_length) - Maximum length for a special string.
- [`MONGODB`](#mongodb) - Number format for a [`MongoDB`] literal floating-point number.
- [`MYSQL`](#mysql) - Number format for a [`MySQL`] literal floating-point number.
- [`OBJECTIVEC_LITERAL`](#objectivec_literal) - Number format for an [`Objective-C`] literal floating-point number.
- [`OBJECTIVEC_STRING`](#objectivec_string) - Number format to parse an [`Objective-C`] float from string.
- [`OCAML_LITERAL`](#ocaml_literal) - Number format for an [`OCaml`] literal floating-point number.
- [`PERL_LITERAL`](#perl_literal) - Number format for a [`Perl`] literal floating-point number.
- [`PHP_LITERAL`](#php_literal) - Number format for a [`PHP`] literal floating-point number.
- [`POSTGRESQL`](#postgresql) - Number format for a [`PostgreSQL`] literal floating-point number.
- [`PYTHON_LITERAL`](#python_literal) - Number format for a [`Python`] literal floating-point number.
- [`REASONML_LITERAL`](#reasonml_literal) - Number format for an [`ReasonML`] literal floating-point number.
- [`RUBY_LITERAL`](#ruby_literal) - Number format for a [`Ruby`] literal floating-point number.
- [`RUBY_STRING`](#ruby_string) - Number format to parse a [`Ruby`] float from string.
- [`RUST_LITERAL`](#rust_literal) - Number format for a [`Rust`] literal floating-point number.
- [`R_LITERAL`](#r_literal) - Number format for an [`R`] literal floating-point number.
- [`SAGE_LITERAL`](#sage_literal) - Number format for a [`Sage`] literal floating-point number.
- [`SCALA_LITERAL`](#scala_literal) - Number format for a [`Scala`] literal floating-point number.
- [`SCALA_STRING`](#scala_string) - Number format to parse a [`Scala`] float from string.
- [`SQLITE`](#sqlite) - Number format for a [`SQLite`] literal floating-point number.
- [`STANDARD`](#standard) - Standard number format.
- [`SWIFT_LITERAL`](#swift_literal) - Number format for a [`Swift`] literal floating-point number.
- [`TOML`](#toml) - Number format for a [`TOML`][`TOML-REF`] literal floating-point number.
- [`VB_LITERAL`](#vb_literal) - Number format for a [`Visual Basic`] literal floating-point number.
- [`VB_STRING`](#vb_string) - Number format to parse a [`Visual Basic`] float from string.
- [`XML`](#xml) - Number format for an [`XML`][`XML-REF`] literal floating-point number.
- [`YAML`](#yaml) - Number format for a [`YAML`][`YAML-REF`] literal floating-point number.
- [`ZIG_LITERAL`](#zig_literal) - Number format for a [`Zig`] literal floating-point number.

---

## lexical_write_float::options::CARAT_EXPONENT

*Constant*: `Options`

Numerical format where `^` is used as the exponent notation character.

This isn't very common, but is useful when `e` or `p` are valid digits.



## lexical_write_float::options::CLOJURE_LITERAL

*Constant*: `Options`

Number format for a [`Clojure`] literal floating-point number.

[`Clojure`]: https://clojure.org/



## lexical_write_float::options::CLOJURE_STRING

*Constant*: `Options`

Number format to parse a [`Clojure`] float from string.

[`Clojure`]: https://clojure.org/



## lexical_write_float::options::COBOL_LITERAL

*Constant*: `Options`

Number format for a [`COBOL`] literal floating-point number.

[`Cobol`]: https://www.ibm.com/think/topics/cobol



## lexical_write_float::options::COBOL_STRING

*Constant*: `Options`

Number format to parse a [`COBOL`] float from string.

[`Cobol`]: https://www.ibm.com/think/topics/cobol



## lexical_write_float::options::COFFEESCRIPT_LITERAL

*Constant*: `Options`

Number format for a [`Coffeescript`] literal floating-point number.

[`Coffeescript`]: https://coffeescript.org/



## lexical_write_float::options::COFFEESCRIPT_STRING

*Constant*: `Options`

Number format to parse a [`Coffeescript`] float from string.

[`Coffeescript`]: https://coffeescript.org/



## lexical_write_float::options::CSHARP_LITERAL

*Constant*: `Options`

Number format for a [`C#`] literal floating-point number.

[`C#`]: https://learn.microsoft.com/en-us/dotnet/csharp/



## lexical_write_float::options::CSHARP_STRING

*Constant*: `Options`

Number format to parse a [`C#`] float from string.

[`C#`]: https://learn.microsoft.com/en-us/dotnet/csharp/



## lexical_write_float::options::CXX_LITERAL

*Constant*: `Options`

Number format for a [`C++`] literal floating-point number.

[`C++`]: https://en.cppreference.com/w/



## lexical_write_float::options::C_LITERAL

*Constant*: `Options`

Number format for a [`C`] literal floating-point number.

[`C`]: https://en.cppreference.com/w/c



## lexical_write_float::options::DECIMAL_COMMA

*Constant*: `Options`

Numerical format with a decimal comma.

This is the standard numerical format for most of the world.



## lexical_write_float::options::D_LITERAL

*Constant*: `Options`

Number format for a [`D`] literal floating-point number.

[`D`]: https://dlang.org/



## lexical_write_float::options::ELIXIR_LITERAL

*Constant*: `Options`

Number format for an [`Elixir`] literal floating-point number.

[`Elixir`]: https://elixir-lang.org/



## lexical_write_float::options::ELIXIR_STRING

*Constant*: `Options`

Number format to parse an [`Elixir`] float from string.

[`Elixir`]: https://elixir-lang.org/



## lexical_write_float::options::ELM_LITERAL

*Constant*: `Options`

Number format for an [`Elm`] literal floating-point number.

[`Elm`]: https://elm-lang.org/



## lexical_write_float::options::ELM_STRING

*Constant*: `Options`

Number format to parse an [`Elm`] float from string.

[`Elm`]: https://elm-lang.org/



## lexical_write_float::options::ERLANG_LITERAL

*Constant*: `Options`

Number format for an [`Erlang`] literal floating-point number.

[`Erlang`]: https://www.erlang.org/



## lexical_write_float::options::ERLANG_STRING

*Constant*: `Options`

Number format to parse an [`Erlang`] float from string.

[`Erlang`]: https://www.erlang.org/



## lexical_write_float::options::FORTRAN_LITERAL

*Constant*: `Options`

Number format for a [`FORTRAN`] literal floating-point number.

[`FORTRAN`]: https://fortran-lang.org/



## lexical_write_float::options::FSHARP_LITERAL

*Constant*: `Options`

Number format for an [`F#`] literal floating-point number.

[`F#`]: https://fsharp.org/



## lexical_write_float::options::GAMBITC_LITERAL

*Constant*: `Options`

Number format for a [`Gambit-C`] literal floating-point number.

[`Gambit-C`]: https://gambitscheme.org/



## lexical_write_float::options::GAMBITC_STRING

*Constant*: `Options`

Number format to parse a [`Gambit-C`] float from string.

[`Gambit-C`]: https://gambitscheme.org/



## lexical_write_float::options::GO_LITERAL

*Constant*: `Options`

Number format for a [`Golang`] literal floating-point number.

[`Golang`]: https://go.dev/



## lexical_write_float::options::GUILE_LITERAL

*Constant*: `Options`

Number format for a [`Guile`] literal floating-point number.

[`Guile`]: https://www.gnu.org/software/guile/



## lexical_write_float::options::GUILE_STRING

*Constant*: `Options`

Number format to parse a [`Guile`] float from string.

[`Guile`]: https://www.gnu.org/software/guile/



## lexical_write_float::options::HASKELL_LITERAL

*Constant*: `Options`

Number format for a [`Haskell`] literal floating-point number.

[`Haskell`]: https://www.haskell.org/



## lexical_write_float::options::HASKELL_STRING

*Constant*: `Options`

Number format to parse a [`Haskell`] float from string.

[`Haskell`]: https://www.haskell.org/



## lexical_write_float::options::HEX_FLOAT

*Constant*: `Options`

Numerical format for hexadecimal floats, which use a `p` exponent.



## lexical_write_float::options::JAVASCRIPT_LITERAL

*Constant*: `Options`

Number format for a [`Javascript`] literal floating-point number.

[`Javascript`]: https://developer.mozilla.org/en-US/docs/Web/JavaScript



## lexical_write_float::options::JAVASCRIPT_STRING

*Constant*: `Options`

Number format to parse a [`Javascript`] float from string.

[`Javascript`]: https://developer.mozilla.org/en-US/docs/Web/JavaScript



## lexical_write_float::options::JAVA_LITERAL

*Constant*: `Options`

Number format for a [`Java`] literal floating-point number.

[`Java`]: https://www.java.com/en/



## lexical_write_float::options::JAVA_STRING

*Constant*: `Options`

Number format to parse a [`Java`] float from string.

[`Java`]: https://www.java.com/en/



## lexical_write_float::options::JSON

*Constant*: `Options`

Number format for a [`JSON`][`JSON-REF`] literal floating-point number.

[`JSON-REF`]: https://www.json.org/json-en.html



## lexical_write_float::options::JULIA_LITERAL

*Constant*: `Options`

Number format for a [`Julia`] literal floating-point number.

[`Julia`]: https://julialang.org/



## lexical_write_float::options::KAWA_LITERAL

*Constant*: `Options`

Number format for a [`Kawa`] literal floating-point number.

[`Kawa`]: https://www.gnu.org/software/kawa/



## lexical_write_float::options::KAWA_STRING

*Constant*: `Options`

Number format to parse a [`Kawa`] float from string.

[`Kawa`]: https://www.gnu.org/software/kawa/



## lexical_write_float::options::KOTLIN_LITERAL

*Constant*: `Options`

Number format for a [`Kotlin`] literal floating-point number.

[`Kotlin`]: https://kotlinlang.org/



## lexical_write_float::options::KOTLIN_STRING

*Constant*: `Options`

Number format to parse a [`Kotlin`] float from string.

[`Kotlin`]: https://kotlinlang.org/



## lexical_write_float::options::MATLAB_LITERAL

*Constant*: `Options`

Number format for a [`MATLAB`] literal floating-point number.

[`Matlab`]: https://www.mathworks.com/products/matlab.html



## lexical_write_float::options::MAX_SPECIAL_STRING_LENGTH

*Constant*: `usize`

Maximum length for a special string.



## lexical_write_float::options::MONGODB

*Constant*: `Options`

Number format for a [`MongoDB`] literal floating-point number.

[`MongoDB`]: https://www.mongodb.com/



## lexical_write_float::options::MYSQL

*Constant*: `Options`

Number format for a [`MySQL`] literal floating-point number.

[`MySQL`]: https://www.mysql.com/



## lexical_write_float::options::OBJECTIVEC_LITERAL

*Constant*: `Options`

Number format for an [`Objective-C`] literal floating-point number.

[`Objective-C`]: https://en.wikipedia.org/wiki/Objective-C



## lexical_write_float::options::OBJECTIVEC_STRING

*Constant*: `Options`

Number format to parse an [`Objective-C`] float from string.

[`Objective-C`]: https://en.wikipedia.org/wiki/Objective-C



## lexical_write_float::options::OCAML_LITERAL

*Constant*: `Options`

Number format for an [`OCaml`] literal floating-point number.

[`OCaml`]: https://ocaml.org/



## lexical_write_float::options::Options

*Struct*

Options to customize writing floats.

This enables extensive control over how the float is written, from
control characters like the decimal point, to the use of exponent
notation, and the number of significant digits.

# Examples

Writing a simple float with custom special strings and
formatting integral floats as integers can be done as:

```rust
use core::str;

use lexical_write_float::{Options, ToLexical, ToLexicalWithOptions};
use lexical_write_float::format::STANDARD;

const OPTS: Options = Options::builder()
    .trim_floats(true)
    .nan_string(Some(b"NaN"))
    .inf_string(Some(b"Inf"))
    .build_strict();

const SIZE: usize = OPTS.buffer_size_const::<f64, STANDARD>();
let mut buffer = [0u8; SIZE];

// trim floats
let digits = 12345.0f64.to_lexical_with_options::<STANDARD>(&mut buffer, &OPTS);
assert_eq!(str::from_utf8(digits), Ok("12345"));

// don't trim floats
let digits = 12345.0f64.to_lexical(&mut buffer);
assert_eq!(str::from_utf8(digits), Ok("12345.0"));
```

**Methods:**

- `fn new() -> Self` - Create options with default values.
- `fn from_radix(radix: u8) -> Self` - Create the default options for a given radix.
- `fn buffer_size_const<T, const FORMAT>(self: &Self) -> usize` - Get an upper bound on the required buffer size.
- `fn is_valid(self: &Self) -> bool` - Check if the options state is valid.
- `fn max_significant_digits(self: &Self) -> OptionUsize` - Get the maximum number of significant digits to write.
- `fn min_significant_digits(self: &Self) -> OptionUsize` - Get the minimum number of significant digits to write.
- `fn positive_exponent_break(self: &Self) -> OptionI32` - Get the maximum exponent prior to using scientific notation.
- `fn negative_exponent_break(self: &Self) -> OptionI32` - Get the minimum exponent prior to using scientific notation.
- `fn round_mode(self: &Self) -> RoundMode` - Get the rounding mode for writing digits with precision control.
- `fn trim_floats(self: &Self) -> bool` - Get if we should trim a trailing `".0"` from integral floats.
- `fn exponent(self: &Self) -> u8` - Get the character to designate the exponent component of a float.
- `fn decimal_point(self: &Self) -> u8` - Get the character to separate the integer from the fraction components.
- `fn nan_string(self: &Self) -> Option<&'static [u8]>` - Get the string representation for `NaN`.
- `fn inf_string(self: &Self) -> Option<&'static [u8]>` - Get the string representation for `Infinity`.
- `fn infinity_string(self: &Self) -> Option<&'static [u8]>` - Get the string representation for `Infinity`. Alias for [`inf_string`].
- `fn set_max_significant_digits(self: & mut Self, max_significant_digits: OptionUsize)` - Set the maximum number of significant digits to write.
- `fn set_min_significant_digits(self: & mut Self, min_significant_digits: OptionUsize)` - Set the minimum number of significant digits to write.
- `fn set_positive_exponent_break(self: & mut Self, positive_exponent_break: OptionI32)` - Set the maximum exponent prior to using scientific notation.
- `fn set_negative_exponent_break(self: & mut Self, negative_exponent_break: OptionI32)` - Set the minimum exponent prior to using scientific notation.
- `fn set_round_mode(self: & mut Self, round_mode: RoundMode)` - Set the rounding mode for writing digits with precision control.
- `fn set_trim_floats(self: & mut Self, trim_floats: bool)` - Set if we should trim a trailing `".0"` from integral floats.
- `fn set_exponent(self: & mut Self, exponent: u8)` - Set the character to designate the exponent component of a float.
- `fn set_decimal_point(self: & mut Self, decimal_point: u8)` - Set the character to separate the integer from the fraction components.
- `fn set_nan_string(self: & mut Self, nan_string: Option<&'static [u8]>)` - Set the string representation for `NaN`.
- `fn set_inf_string(self: & mut Self, inf_string: Option<&'static [u8]>)` - Set the short string representation for `Infinity`
- `fn builder() -> OptionsBuilder` - Get [`OptionsBuilder`] as a static function.
- `fn rebuild(self: &Self) -> OptionsBuilder` - Create [`OptionsBuilder`] using existing values.

**Traits:** Eq

**Trait Implementations:**

- **WriteOptions**
  - `fn is_valid(self: &Self) -> bool`
  - `fn buffer_size<T, const FORMAT>(self: &Self) -> usize` - Get an upper bound on the required buffer size.
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## lexical_write_float::options::OptionsBuilder

*Struct*

Builder for [`Options`].

This enables extensive control over how the float is written, from
control characters like the decimal point, to the use of exponent
notation, and the number of significant digits.

# Examples

For example, to customize the writing of numbers for new exponent
and decimal point characters, you would use:

```rust
# use core::{num, str};
use lexical_write_float::{FormattedSize, Options, ToLexicalWithOptions};
use lexical_write_float::format::STANDARD;

let value = 1.234e45f64;

const CUSTOM: Options = Options::builder()
    // write exponents as "1.2^10" and not "1.2e10"
    .exponent(b'^')
    // use the European decimal point, so "1,2" and not "1.2"
    .decimal_point(b',')
    .build_strict();

const BUFFER_SIZE: usize = CUSTOM.buffer_size_const::<f64, STANDARD>();
let mut buffer = [0u8; BUFFER_SIZE];
let digits = value.to_lexical_with_options::<STANDARD>(&mut buffer, &CUSTOM);
assert_eq!(str::from_utf8(digits), Ok("1,234^45"));
```

**Methods:**

- `fn new() -> Self`
- `fn get_max_significant_digits(self: &Self) -> OptionUsize` - Get the maximum number of significant digits to write.
- `fn get_min_significant_digits(self: &Self) -> OptionUsize` - Get the minimum number of significant digits to write.
- `fn get_positive_exponent_break(self: &Self) -> OptionI32` - Get the maximum exponent prior to using scientific notation.
- `fn get_negative_exponent_break(self: &Self) -> OptionI32` - Get the minimum exponent prior to using scientific notation.
- `fn get_round_mode(self: &Self) -> RoundMode` - Get the rounding mode for writing digits with precision control.
- `fn get_trim_floats(self: &Self) -> bool` - Get if we should trim a trailing `".0"` from integral floats.
- `fn get_exponent(self: &Self) -> u8` - Get the character to designate the exponent component of a float.
- `fn get_decimal_point(self: &Self) -> u8` - Get the character to separate the integer from the fraction components.
- `fn get_nan_string(self: &Self) -> Option<&'static [u8]>` - Get the string representation for `NaN`.
- `fn get_inf_string(self: &Self) -> Option<&'static [u8]>` - Get the string representation for `Infinity`.
- `fn get_infinity_string(self: &Self) -> Option<&'static [u8]>` - Get the string representation for `Infinity`. Alias for
- `fn max_significant_digits(self: Self, max_significant_digits: OptionUsize) -> Self` - Set the maximum number of significant digits to write.
- `fn min_significant_digits(self: Self, min_significant_digits: OptionUsize) -> Self` - Set the minimum number of significant digits to write.
- `fn positive_exponent_break(self: Self, positive_exponent_break: OptionI32) -> Self` - Set the maximum exponent prior to using scientific notation.
- `fn negative_exponent_break(self: Self, negative_exponent_break: OptionI32) -> Self` - Set the minimum exponent prior to using scientific notation.
- `fn round_mode(self: Self, round_mode: RoundMode) -> Self` - Set the rounding mode for writing digits with precision control.
- `fn trim_floats(self: Self, trim_floats: bool) -> Self` - Set if we should trim a trailing `".0"` from integral floats.
- `fn exponent(self: Self, exponent: u8) -> Self` - Set the character to designate the exponent component of a float.
- `fn decimal_point(self: Self, decimal_point: u8) -> Self` - Set the character to separate the integer from the fraction components.
- `fn nan_string(self: Self, nan_string: Option<&'static [u8]>) -> Self` - Set the string representation for `NaN`.
- `fn inf_string(self: Self, inf_string: Option<&'static [u8]>) -> Self` - Set the string representation for `Infinity`.
- `fn infinity_string(self: Self, inf_string: Option<&'static [u8]>) -> Self` - Set the string representation for `Infinity`. Alias for [`inf_string`].
- `fn is_valid(self: &Self) -> bool` - Check if the builder state is valid.
- `fn build_unchecked(self: &Self) -> Options` - Build the [`Options`] struct without validation.
- `fn build_strict(self: &Self) -> Options` - Build the [`Options`] struct, panicking if the builder is invalid.
- `fn build(self: &Self) -> Result<Options>` - Build the [`Options`] struct.

**Traits:** Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## lexical_write_float::options::PERL_LITERAL

*Constant*: `Options`

Number format for a [`Perl`] literal floating-point number.

[`Perl`]: https://www.perl.org/



## lexical_write_float::options::PHP_LITERAL

*Constant*: `Options`

Number format for a [`PHP`] literal floating-point number.

[`PHP`]: https://www.php.net/



## lexical_write_float::options::POSTGRESQL

*Constant*: `Options`

Number format for a [`PostgreSQL`] literal floating-point number.

[`PostgreSQL`]: https://www.postgresql.org/



## lexical_write_float::options::PYTHON_LITERAL

*Constant*: `Options`

Number format for a [`Python`] literal floating-point number.

[`Python`]: https://www.python.org/



## lexical_write_float::options::REASONML_LITERAL

*Constant*: `Options`

Number format for an [`ReasonML`] literal floating-point number.

[`ReasonML`]: https://reasonml.github.io/



## lexical_write_float::options::RUBY_LITERAL

*Constant*: `Options`

Number format for a [`Ruby`] literal floating-point number.

[`Ruby`]: https://www.ruby-lang.org/en/



## lexical_write_float::options::RUBY_STRING

*Constant*: `Options`

Number format to parse a [`Ruby`] float from string.

[`Ruby`]: https://www.ruby-lang.org/en/



## lexical_write_float::options::RUST_LITERAL

*Constant*: `Options`

Number format for a [`Rust`] literal floating-point number.

[`Rust`]: https://www.rust-lang.org/



## lexical_write_float::options::R_LITERAL

*Constant*: `Options`

Number format for an [`R`] literal floating-point number.

[`R`]: https://www.r-project.org/



## lexical_write_float::options::RoundMode

*Enum*

Enumeration for how to round floats with precision control.

For example, using [`Round`][RoundMode::Round], `1.2345` rounded
to 4 digits would be `1.235`, while [`Truncate`][RoundMode::Truncate]
would be `1.234`.

**Variants:**
- `Round` - Round to the nearest float string with the given number of significant
- `Truncate` - Truncate the float string with the given number of significant digits.

**Methods:**

- `fn prefer_round_down(self: &Self, significand: u64) -> bool` - Determine if we should round down.

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## lexical_write_float::options::SAGE_LITERAL

*Constant*: `Options`

Number format for a [`Sage`] literal floating-point number.

[`Sage`]: https://www.sagemath.org/



## lexical_write_float::options::SCALA_LITERAL

*Constant*: `Options`

Number format for a [`Scala`] literal floating-point number.

[`Scala`]: https://www.scala-lang.org/



## lexical_write_float::options::SCALA_STRING

*Constant*: `Options`

Number format to parse a [`Scala`] float from string.

[`Scala`]: https://www.scala-lang.org/



## lexical_write_float::options::SQLITE

*Constant*: `Options`

Number format for a [`SQLite`] literal floating-point number.

[`SQLite`]: https://www.sqlite.org/



## lexical_write_float::options::STANDARD

*Constant*: `Options`

Standard number format.



## lexical_write_float::options::SWIFT_LITERAL

*Constant*: `Options`

Number format for a [`Swift`] literal floating-point number.

[`Swift`]: https://developer.apple.com/swift/



## lexical_write_float::options::TOML

*Constant*: `Options`

Number format for a [`TOML`][`TOML-REF`] literal floating-point number.

[`TOML-REF`]: https://toml.io/en/



## lexical_write_float::options::VB_LITERAL

*Constant*: `Options`

Number format for a [`Visual Basic`] literal floating-point number.

[`Visual Basic`]: https://learn.microsoft.com/en-us/dotnet/visual-basic/



## lexical_write_float::options::VB_STRING

*Constant*: `Options`

Number format to parse a [`Visual Basic`] float from string.

[`Visual Basic`]: https://learn.microsoft.com/en-us/dotnet/visual-basic/



## lexical_write_float::options::XML

*Constant*: `Options`

Number format for an [`XML`][`XML-REF`] literal floating-point number.

[`XML-REF`]: https://en.wikipedia.org/wiki/XML



## lexical_write_float::options::YAML

*Constant*: `Options`

Number format for a [`YAML`][`YAML-REF`] literal floating-point number.

[`YAML-REF`]: https://yaml.org/



## lexical_write_float::options::ZIG_LITERAL

*Constant*: `Options`

Number format for a [`Zig`] literal floating-point number.

[`Zig`]: https://ziglang.org/



