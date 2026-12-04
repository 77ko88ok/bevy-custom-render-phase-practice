**lexical_parse_float > options**

# Module: options

## Contents

**Structs**

- [`Options`](#options) - Options to customize parsing floats.
- [`OptionsBuilder`](#optionsbuilder) - Builder for [`Options`].

**Constants**

- [`CARAT_EXPONENT`](#carat_exponent) - Numerical format where `^` is used as the exponent notation character.
- [`CLOJURE_LITERAL`](#clojure_literal) - Number format for a `Clojure` literal floating-point number.
- [`CLOJURE_STRING`](#clojure_string) - Number format to parse a `Clojure` float from string.
- [`COBOL_LITERAL`](#cobol_literal) - Number format for a `COBOL` literal floating-point number.
- [`COBOL_STRING`](#cobol_string) - Number format to parse a `COBOL` float from string.
- [`COFFEESCRIPT_LITERAL`](#coffeescript_literal) - Number format for a `Coffeescript` literal floating-point number.
- [`COFFEESCRIPT_STRING`](#coffeescript_string) - Number format to parse a `Coffeescript` float from string.
- [`CSHARP_LITERAL`](#csharp_literal) - Number format for a `C#` literal floating-point number.
- [`CSHARP_STRING`](#csharp_string) - Number format to parse a `C#` float from string.
- [`CXX_LITERAL`](#cxx_literal) - Number format for a `C++` literal floating-point number.
- [`C_LITERAL`](#c_literal) - Number format for a `C` literal floating-point number.
- [`DECIMAL_COMMA`](#decimal_comma) - Numerical format with a decimal comma.
- [`D_LITERAL`](#d_literal) - Number format for a `D` literal floating-point number.
- [`ELIXIR_LITERAL`](#elixir_literal) - Number format for an `Elixir` literal floating-point number.
- [`ELIXIR_STRING`](#elixir_string) - Number format to parse an `Elixir` float from string.
- [`ELM_LITERAL`](#elm_literal) - Number format for an `Elm` literal floating-point number.
- [`ELM_STRING`](#elm_string) - Number format to parse an `Elm` float from string.
- [`ERLANG_LITERAL`](#erlang_literal) - Number format for an `Erlang` literal floating-point number.
- [`ERLANG_STRING`](#erlang_string) - Number format to parse an `Erlang` float from string.
- [`FORTRAN_LITERAL`](#fortran_literal) - Number format for a `FORTRAN` literal floating-point number.
- [`FSHARP_LITERAL`](#fsharp_literal) - Number format for an `F#` literal floating-point number.
- [`GAMBITC_LITERAL`](#gambitc_literal) - Number format for a `Gambit-C` literal floating-point number.
- [`GAMBITC_STRING`](#gambitc_string) - Number format to parse a `Gambit-C` float from string.
- [`GO_LITERAL`](#go_literal) - Number format for a `Go` literal floating-point number.
- [`GUILE_LITERAL`](#guile_literal) - Number format for a `Guile` literal floating-point number.
- [`GUILE_STRING`](#guile_string) - Number format to parse a `Guile` float from string.
- [`HASKELL_LITERAL`](#haskell_literal) - Number format for a `Haskell` literal floating-point number.
- [`HASKELL_STRING`](#haskell_string) - Number format to parse a `Haskell` float from string.
- [`HEX_FLOAT`](#hex_float) - Numerical format for hexadecimal floats, which use a `p` exponent.
- [`JAVASCRIPT_LITERAL`](#javascript_literal) - Number format for a `Javascript` literal floating-point number.
- [`JAVASCRIPT_STRING`](#javascript_string) - Number format to parse a `Javascript` float from string.
- [`JAVA_LITERAL`](#java_literal) - Number format for a `Java` literal floating-point number.
- [`JAVA_STRING`](#java_string) - Number format to parse a `Java` float from string.
- [`JSON`](#json) - Number format for a `JSON` literal floating-point number.
- [`JULIA_LITERAL`](#julia_literal) - Number format for a `Julia` literal floating-point number.
- [`KAWA_LITERAL`](#kawa_literal) - Number format for a `Kawa` literal floating-point number.
- [`KAWA_STRING`](#kawa_string) - Number format to parse a `Kawa` float from string.
- [`KOTLIN_LITERAL`](#kotlin_literal) - Number format for a `Kotlin` literal floating-point number.
- [`KOTLIN_STRING`](#kotlin_string) - Number format to parse a `Kotlin` float from string.
- [`MATLAB_LITERAL`](#matlab_literal) - Number format for a `MATLAB` literal floating-point number.
- [`MAX_SPECIAL_STRING_LENGTH`](#max_special_string_length) - Maximum length for a special string.
- [`MONGODB`](#mongodb) - Number format for a `MongoDB` literal floating-point number.
- [`MYSQL`](#mysql) - Number format for a `MySQL` literal floating-point number.
- [`OBJECTIVEC_LITERAL`](#objectivec_literal) - Number format for an `Objective-C` literal floating-point number.
- [`OBJECTIVEC_STRING`](#objectivec_string) - Number format to parse an `Objective-C` float from string.
- [`OCAML_LITERAL`](#ocaml_literal) - Number format for an `OCaml` literal floating-point number.
- [`PERL_LITERAL`](#perl_literal) - Number format for a `Perl` literal floating-point number.
- [`PHP_LITERAL`](#php_literal) - Number format for a `PHP` literal floating-point number.
- [`POSTGRESQL`](#postgresql) - Number format for a `PostgreSQL` literal floating-point number.
- [`PYTHON_LITERAL`](#python_literal) - Number format for a `Python` literal floating-point number.
- [`REASONML_LITERAL`](#reasonml_literal) - Number format for an `ReasonML` literal floating-point number.
- [`RUBY_LITERAL`](#ruby_literal) - Number format for a `Ruby` literal floating-point number.
- [`RUBY_STRING`](#ruby_string) - Number format to parse a `Ruby` float from string.
- [`RUST_LITERAL`](#rust_literal) - Number format for a `Rust` literal floating-point number.
- [`R_LITERAL`](#r_literal) - Number format for an `R` literal floating-point number.
- [`SAGE_LITERAL`](#sage_literal) - Number format for a `Sage` literal floating-point number.
- [`SCALA_LITERAL`](#scala_literal) - Number format for a `Scala` literal floating-point number.
- [`SCALA_STRING`](#scala_string) - Number format to parse a `Scala` float from string.
- [`SQLITE`](#sqlite) - Number format for a `SQLite` literal floating-point number.
- [`STANDARD`](#standard) - Standard number format.
- [`SWIFT_LITERAL`](#swift_literal) - Number format for a `Swift` literal floating-point number.
- [`TOML`](#toml) - Number format for a `TOML` literal floating-point number.
- [`VB_LITERAL`](#vb_literal) - Number format for a Visual Basic literal floating-point number.
- [`VB_STRING`](#vb_string) - Number format to parse a `Visual Basic` float from string.
- [`XML`](#xml) - Number format for an `XML` literal floating-point number.
- [`YAML`](#yaml) - Number format for a `YAML` literal floating-point number.
- [`ZIG_LITERAL`](#zig_literal) - Number format for a `Zig` literal floating-point number.

---

## lexical_parse_float::options::CARAT_EXPONENT

*Constant*: `Options`

Numerical format where `^` is used as the exponent notation character.
This isn't very common, but is useful when `e` or `p` are valid digits.



## lexical_parse_float::options::CLOJURE_LITERAL

*Constant*: `Options`

Number format for a `Clojure` literal floating-point number.



## lexical_parse_float::options::CLOJURE_STRING

*Constant*: `Options`

Number format to parse a `Clojure` float from string.



## lexical_parse_float::options::COBOL_LITERAL

*Constant*: `Options`

Number format for a `COBOL` literal floating-point number.



## lexical_parse_float::options::COBOL_STRING

*Constant*: `Options`

Number format to parse a `COBOL` float from string.



## lexical_parse_float::options::COFFEESCRIPT_LITERAL

*Constant*: `Options`

Number format for a `Coffeescript` literal floating-point number.



## lexical_parse_float::options::COFFEESCRIPT_STRING

*Constant*: `Options`

Number format to parse a `Coffeescript` float from string.



## lexical_parse_float::options::CSHARP_LITERAL

*Constant*: `Options`

Number format for a `C#` literal floating-point number.



## lexical_parse_float::options::CSHARP_STRING

*Constant*: `Options`

Number format to parse a `C#` float from string.



## lexical_parse_float::options::CXX_LITERAL

*Constant*: `Options`

Number format for a `C++` literal floating-point number.



## lexical_parse_float::options::C_LITERAL

*Constant*: `Options`

Number format for a `C` literal floating-point number.



## lexical_parse_float::options::DECIMAL_COMMA

*Constant*: `Options`

Numerical format with a decimal comma.
This is the standard numerical format for most of the world.



## lexical_parse_float::options::D_LITERAL

*Constant*: `Options`

Number format for a `D` literal floating-point number.



## lexical_parse_float::options::ELIXIR_LITERAL

*Constant*: `Options`

Number format for an `Elixir` literal floating-point number.



## lexical_parse_float::options::ELIXIR_STRING

*Constant*: `Options`

Number format to parse an `Elixir` float from string.



## lexical_parse_float::options::ELM_LITERAL

*Constant*: `Options`

Number format for an `Elm` literal floating-point number.



## lexical_parse_float::options::ELM_STRING

*Constant*: `Options`

Number format to parse an `Elm` float from string.



## lexical_parse_float::options::ERLANG_LITERAL

*Constant*: `Options`

Number format for an `Erlang` literal floating-point number.



## lexical_parse_float::options::ERLANG_STRING

*Constant*: `Options`

Number format to parse an `Erlang` float from string.



## lexical_parse_float::options::FORTRAN_LITERAL

*Constant*: `Options`

Number format for a `FORTRAN` literal floating-point number.



## lexical_parse_float::options::FSHARP_LITERAL

*Constant*: `Options`

Number format for an `F#` literal floating-point number.



## lexical_parse_float::options::GAMBITC_LITERAL

*Constant*: `Options`

Number format for a `Gambit-C` literal floating-point number.



## lexical_parse_float::options::GAMBITC_STRING

*Constant*: `Options`

Number format to parse a `Gambit-C` float from string.



## lexical_parse_float::options::GO_LITERAL

*Constant*: `Options`

Number format for a `Go` literal floating-point number.



## lexical_parse_float::options::GUILE_LITERAL

*Constant*: `Options`

Number format for a `Guile` literal floating-point number.



## lexical_parse_float::options::GUILE_STRING

*Constant*: `Options`

Number format to parse a `Guile` float from string.



## lexical_parse_float::options::HASKELL_LITERAL

*Constant*: `Options`

Number format for a `Haskell` literal floating-point number.



## lexical_parse_float::options::HASKELL_STRING

*Constant*: `Options`

Number format to parse a `Haskell` float from string.



## lexical_parse_float::options::HEX_FLOAT

*Constant*: `Options`

Numerical format for hexadecimal floats, which use a `p` exponent.



## lexical_parse_float::options::JAVASCRIPT_LITERAL

*Constant*: `Options`

Number format for a `Javascript` literal floating-point number.



## lexical_parse_float::options::JAVASCRIPT_STRING

*Constant*: `Options`

Number format to parse a `Javascript` float from string.



## lexical_parse_float::options::JAVA_LITERAL

*Constant*: `Options`

Number format for a `Java` literal floating-point number.



## lexical_parse_float::options::JAVA_STRING

*Constant*: `Options`

Number format to parse a `Java` float from string.



## lexical_parse_float::options::JSON

*Constant*: `Options`

Number format for a `JSON` literal floating-point number.



## lexical_parse_float::options::JULIA_LITERAL

*Constant*: `Options`

Number format for a `Julia` literal floating-point number.



## lexical_parse_float::options::KAWA_LITERAL

*Constant*: `Options`

Number format for a `Kawa` literal floating-point number.



## lexical_parse_float::options::KAWA_STRING

*Constant*: `Options`

Number format to parse a `Kawa` float from string.



## lexical_parse_float::options::KOTLIN_LITERAL

*Constant*: `Options`

Number format for a `Kotlin` literal floating-point number.



## lexical_parse_float::options::KOTLIN_STRING

*Constant*: `Options`

Number format to parse a `Kotlin` float from string.



## lexical_parse_float::options::MATLAB_LITERAL

*Constant*: `Options`

Number format for a `MATLAB` literal floating-point number.



## lexical_parse_float::options::MAX_SPECIAL_STRING_LENGTH

*Constant*: `usize`

Maximum length for a special string.



## lexical_parse_float::options::MONGODB

*Constant*: `Options`

Number format for a `MongoDB` literal floating-point number.



## lexical_parse_float::options::MYSQL

*Constant*: `Options`

Number format for a `MySQL` literal floating-point number.



## lexical_parse_float::options::OBJECTIVEC_LITERAL

*Constant*: `Options`

Number format for an `Objective-C` literal floating-point number.



## lexical_parse_float::options::OBJECTIVEC_STRING

*Constant*: `Options`

Number format to parse an `Objective-C` float from string.



## lexical_parse_float::options::OCAML_LITERAL

*Constant*: `Options`

Number format for an `OCaml` literal floating-point number.



## lexical_parse_float::options::Options

*Struct*

Options to customize parsing floats.

This enables extensive control over how the float is parsed, from
control characters like the decimal point and the valid non-finite
float representations.

# Examples

```rust
use lexical_parse_float::{FromLexicalWithOptions, Options};
use lexical_parse_float::format::STANDARD;

const OPTIONS: Options = Options::builder()
    .lossy(true)
    .nan_string(Some(b"NaN"))
    .inf_string(Some(b"Inf"))
    .infinity_string(Some(b"Infinity"))
    .build_strict();

let value = "1.2345e300";
let result = f64::from_lexical_with_options::<STANDARD>(value.as_bytes(), &OPTIONS);
assert_eq!(result, Ok(1.2345e300));

let value = "NaN";
let result = f64::from_lexical_with_options::<STANDARD>(value.as_bytes(), &OPTIONS);
assert_eq!(result.map(|x| x.is_nan()), Ok(true));
```

**Methods:**

- `fn new() -> Self` - Create options with default values.
- `fn from_radix(radix: u8) -> Self` - Create the default options for a given radix.
- `fn is_valid(self: &Self) -> bool` - Check if the options state is valid.
- `fn lossy(self: &Self) -> bool` - Get if we disable the use of arbitrary-precision arithmetic.
- `fn exponent(self: &Self) -> u8` - Get the character to designate the exponent component of a float.
- `fn decimal_point(self: &Self) -> u8` - Get the character to separate the integer from the fraction components.
- `fn nan_string(self: &Self) -> Option<&'static [u8]>` - Get the string representation for `NaN`.
- `fn inf_string(self: &Self) -> Option<&'static [u8]>` - Get the short string representation for `Infinity`.
- `fn infinity_string(self: &Self) -> Option<&'static [u8]>` - Get the long string representation for `Infinity`.
- `fn set_lossy(self: & mut Self, lossy: bool)` - Set if we disable the use of arbitrary-precision arithmetic.
- `fn set_exponent(self: & mut Self, exponent: u8)` - Set the character to designate the exponent component of a float.
- `fn set_decimal_point(self: & mut Self, decimal_point: u8)` - Set the character to separate the integer from the fraction components.
- `fn set_nan_string(self: & mut Self, nan_string: Option<&'static [u8]>)` - Set the string representation for `NaN`.
- `fn set_inf_string(self: & mut Self, inf_string: Option<&'static [u8]>)` - Set the short string representation for `Infinity`
- `fn set_infinity_string(self: & mut Self, infinity_string: Option<&'static [u8]>)` - Set the long string representation for `Infinity`
- `fn builder() -> OptionsBuilder` - Get [`OptionsBuilder`] as a static function.
- `fn rebuild(self: &Self) -> OptionsBuilder` - Create [`OptionsBuilder`] using existing values.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ParseOptions**
  - `fn is_valid(self: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## lexical_parse_float::options::OptionsBuilder

*Struct*

Builder for [`Options`].

This enables extensive control over how the float is parsed, from
control characters like the decimal point and the valid non-finite
float representations.

# Examples

```rust
use lexical_parse_float::{FromLexicalWithOptions, Options};
use lexical_parse_float::format::STANDARD;

const OPTIONS: Options = Options::builder()
    .decimal_point(b',')
    .build_strict();
let value = "1,2345e300";
let result = f64::from_lexical_with_options::<STANDARD>(value.as_bytes(), &OPTIONS);
assert_eq!(result, Ok(1.2345e300));
```

**Methods:**

- `fn new() -> Self` - Create new options builder with default options.
- `fn get_lossy(self: &Self) -> bool` - Get if we disable the use of arbitrary-precision arithmetic.
- `fn get_exponent(self: &Self) -> u8` - Get the character to designate the exponent component of a float.
- `fn get_decimal_point(self: &Self) -> u8` - Get the character to separate the integer from the fraction components.
- `fn get_nan_string(self: &Self) -> Option<&'static [u8]>` - Get the string representation for `NaN`.
- `fn get_inf_string(self: &Self) -> Option<&'static [u8]>` - Get the short string representation for `Infinity`.
- `fn get_infinity_string(self: &Self) -> Option<&'static [u8]>` - Get the long string representation for `Infinity`.
- `fn lossy(self: Self, lossy: bool) -> Self` - Set if we disable the use of arbitrary-precision arithmetic.
- `fn exponent(self: Self, exponent: u8) -> Self` - Set the character to designate the exponent component of a float.
- `fn decimal_point(self: Self, decimal_point: u8) -> Self` - Set the character to separate the integer from the fraction components.
- `fn nan_string(self: Self, nan_string: Option<&'static [u8]>) -> Self` - Set the string representation for `NaN`.
- `fn inf_string(self: Self, inf_string: Option<&'static [u8]>) -> Self` - Set the short string representation for `Infinity`.
- `fn infinity_string(self: Self, infinity_string: Option<&'static [u8]>) -> Self` - Set the long string representation for `Infinity`.
- `fn is_valid(self: &Self) -> bool` - Check if the builder state is valid.
- `fn build_unchecked(self: &Self) -> Options` - Build the [`Options`] struct without validation.
- `fn build_strict(self: &Self) -> Options` - Build the [`Options`] struct, panicking if the builder is invalid.
- `fn build(self: &Self) -> Result<Options>` - Build the [`Options`] struct.

**Traits:** Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`



## lexical_parse_float::options::PERL_LITERAL

*Constant*: `Options`

Number format for a `Perl` literal floating-point number.



## lexical_parse_float::options::PHP_LITERAL

*Constant*: `Options`

Number format for a `PHP` literal floating-point number.



## lexical_parse_float::options::POSTGRESQL

*Constant*: `Options`

Number format for a `PostgreSQL` literal floating-point number.



## lexical_parse_float::options::PYTHON_LITERAL

*Constant*: `Options`

Number format for a `Python` literal floating-point number.



## lexical_parse_float::options::REASONML_LITERAL

*Constant*: `Options`

Number format for an `ReasonML` literal floating-point number.



## lexical_parse_float::options::RUBY_LITERAL

*Constant*: `Options`

Number format for a `Ruby` literal floating-point number.



## lexical_parse_float::options::RUBY_STRING

*Constant*: `Options`

Number format to parse a `Ruby` float from string.
`Ruby` can write NaN and Infinity as strings, but won't round-trip them back to floats.



## lexical_parse_float::options::RUST_LITERAL

*Constant*: `Options`

Number format for a `Rust` literal floating-point number.



## lexical_parse_float::options::R_LITERAL

*Constant*: `Options`

Number format for an `R` literal floating-point number.



## lexical_parse_float::options::SAGE_LITERAL

*Constant*: `Options`

Number format for a `Sage` literal floating-point number.



## lexical_parse_float::options::SCALA_LITERAL

*Constant*: `Options`

Number format for a `Scala` literal floating-point number.



## lexical_parse_float::options::SCALA_STRING

*Constant*: `Options`

Number format to parse a `Scala` float from string.



## lexical_parse_float::options::SQLITE

*Constant*: `Options`

Number format for a `SQLite` literal floating-point number.



## lexical_parse_float::options::STANDARD

*Constant*: `Options`

Standard number format.



## lexical_parse_float::options::SWIFT_LITERAL

*Constant*: `Options`

Number format for a `Swift` literal floating-point number.



## lexical_parse_float::options::TOML

*Constant*: `Options`

Number format for a `TOML` literal floating-point number.



## lexical_parse_float::options::VB_LITERAL

*Constant*: `Options`

Number format for a Visual Basic literal floating-point number.



## lexical_parse_float::options::VB_STRING

*Constant*: `Options`

Number format to parse a `Visual Basic` float from string.



## lexical_parse_float::options::XML

*Constant*: `Options`

Number format for an `XML` literal floating-point number.



## lexical_parse_float::options::YAML

*Constant*: `Options`

Number format for a `YAML` literal floating-point number.



## lexical_parse_float::options::ZIG_LITERAL

*Constant*: `Options`

Number format for a `Zig` literal floating-point number.



