**lexical_util > prebuilt_formats**

# Module: prebuilt_formats

## Contents

**Constants**

- [`C11_HEX_LITERAL`](#c11_hex_literal) - Number format for a [`C11`] literal hexadecimal floating-point number.
- [`C11_HEX_STRING`](#c11_hex_string) - Number format for a [`C11`] string hexadecimal floating-point number.
- [`C11_LITERAL`](#c11_literal) - Number format for a [`C11`] literal floating-point number.
- [`C11_STRING`](#c11_string) - Number format for a [`C11`] string floating-point number.
- [`C18_HEX_LITERAL`](#c18_hex_literal) - Number format for a [`C18`] literal hexadecimal floating-point number.
- [`C18_HEX_STRING`](#c18_hex_string) - Number format for a [`C18`] string hexadecimal floating-point number.
- [`C18_LITERAL`](#c18_literal) - Number format for a [`C18`] literal floating-point number.
- [`C18_STRING`](#c18_string) - Number format for a [`C18`] string floating-point number.
- [`C89_HEX_STRING`](#c89_hex_string) - Number format for a [`C89`] string hexadecimal floating-point number.
- [`C89_LITERAL`](#c89_literal) - Number format for a [`C89`] literal floating-point number.
- [`C89_STRING`](#c89_string) - Number format for a [`C89`] string floating-point number.
- [`C90_HEX_STRING`](#c90_hex_string) - Number format for a [`C90`] string hexadecimal floating-point number.
- [`C90_LITERAL`](#c90_literal) - Number format for a [`C90`] literal floating-point number.
- [`C90_STRING`](#c90_string) - Number format for a [`C90`] string floating-point number.
- [`C99_HEX_LITERAL`](#c99_hex_literal) - Number format for a [`C99`] literal hexadecimal floating-point number.
- [`C99_HEX_STRING`](#c99_hex_string) - Number format for a [`C99`] string hexadecimal floating-point number.
- [`C99_LITERAL`](#c99_literal) - Number format for a [`C99`] literal floating-point number.
- [`C99_STRING`](#c99_string) - Number format for a [`C99`] string floating-point number.
- [`CLOJURE_LITERAL`](#clojure_literal) - Number format for a [`Clojure`] literal floating-point number.
- [`CLOJURE_STRING`](#clojure_string) - Number format to parse a [`Clojure`] float from string.
- [`COBOL_LITERAL`](#cobol_literal) - Number format for a [`Cobol`] literal floating-point number.
- [`COBOL_STRING`](#cobol_string) - Number format to parse a [`Cobol`] float from string.
- [`COFFEESCRIPT_LITERAL`](#coffeescript_literal) - Number format for a [`Coffeescript`] literal floating-point number.
- [`COFFEESCRIPT_STRING`](#coffeescript_string) - Number format to parse a [`Coffeescript`] float from string.
- [`CSHARP1_LITERAL`](#csharp1_literal) - Number format for a [`C#1`] literal floating-point number.
- [`CSHARP1_STRING`](#csharp1_string) - Number format to parse a [`C#1`] float from string.
- [`CSHARP2_LITERAL`](#csharp2_literal) - Number format for a [`C#2`] literal floating-point number.
- [`CSHARP2_STRING`](#csharp2_string) - Number format to parse a [`C#2`] float from string.
- [`CSHARP3_LITERAL`](#csharp3_literal) - Number format for a [`C#3`] literal floating-point number.
- [`CSHARP3_STRING`](#csharp3_string) - Number format to parse a [`C#3`] float from string.
- [`CSHARP4_LITERAL`](#csharp4_literal) - Number format for a [`C#4`] literal floating-point number.
- [`CSHARP4_STRING`](#csharp4_string) - Number format to parse a [`C#4`] float from string.
- [`CSHARP5_LITERAL`](#csharp5_literal) - Number format for a [`C#5`] literal floating-point number.
- [`CSHARP5_STRING`](#csharp5_string) - Number format to parse a [`C#5`] float from string.
- [`CSHARP6_LITERAL`](#csharp6_literal) - Number format for a [`C#6`] literal floating-point number.
- [`CSHARP6_STRING`](#csharp6_string) - Number format to parse a [`C#6`] float from string.
- [`CSHARP7_LITERAL`](#csharp7_literal) - Number format for a [`C#7`] literal floating-point number.
- [`CSHARP7_STRING`](#csharp7_string) - Number format to parse a [`C#7`] float from string.
- [`CSHARP_LITERAL`](#csharp_literal) - Number format for a [`C#`] literal floating-point number.
- [`CSHARP_STRING`](#csharp_string) - Number format to parse a [`C#`] float from string.
- [`CXX03_LITERAL`](#cxx03_literal) - Number format for a [`C++03`] literal floating-point number.
- [`CXX03_STRING`](#cxx03_string) - Number format for a [`C++03`] string floating-point number.
- [`CXX11_HEX_STRING`](#cxx11_hex_string) - Number format for a [`C++11`] string hexadecimal floating-point number.
- [`CXX11_LITERAL`](#cxx11_literal) - Number format for a [`C++11`] literal floating-point number.
- [`CXX11_STRING`](#cxx11_string) - Number format for a [`C++11`] string floating-point number.
- [`CXX14_HEX_STRING`](#cxx14_hex_string) - Number format for a [`C++14`] string hexadecimal floating-point number.
- [`CXX14_LITERAL`](#cxx14_literal) - Number format for a [`C++14`] literal floating-point number.
- [`CXX14_STRING`](#cxx14_string) - Number format for a [`C++14`] string floating-point number.
- [`CXX17_HEX_LITERAL`](#cxx17_hex_literal) - Number format for a [`C++17`] literal hexadecimal floating-point number.
- [`CXX17_HEX_STRING`](#cxx17_hex_string) - Number format for a [`C++17`] string hexadecimal floating-point number.
- [`CXX17_LITERAL`](#cxx17_literal) - Number format for a [`C++17`] literal floating-point number.
- [`CXX17_STRING`](#cxx17_string) - Number format for a [`C++17`] string floating-point number.
- [`CXX20_HEX_LITERAL`](#cxx20_hex_literal) - Number format for a [`C++20`] literal hexadecimal floating-point number.
- [`CXX20_HEX_STRING`](#cxx20_hex_string) - Number format for a [`C++20`] string hexadecimal floating-point number.
- [`CXX20_LITERAL`](#cxx20_literal) - Number format for a [`C++20`] literal floating-point number.
- [`CXX20_STRING`](#cxx20_string) - Number format for a [`C++20`] string floating-point number.
- [`CXX98_LITERAL`](#cxx98_literal) - Number format for a [`C++98`] literal floating-point number.
- [`CXX98_STRING`](#cxx98_string) - Number format for a [`C++98`] string floating-point number.
- [`CXX_HEX_LITERAL`](#cxx_hex_literal) - Number format for a [`C++`] literal hexadecimal floating-point number.
- [`CXX_HEX_STRING`](#cxx_hex_string) - Number format to parse a [`C++`] hexadecimal float from string.
- [`CXX_LITERAL`](#cxx_literal) - Number format for a [`C++`] literal floating-point number.
- [`CXX_STRING`](#cxx_string) - Number format to parse a [`C++`] float from string.
- [`C_HEX_LITERAL`](#c_hex_literal) - Number format for a [`C`] literal hexadecimal floating-point number.
- [`C_HEX_STRING`](#c_hex_string) - Number format to parse a [`C`] hexadecimal float from string.
- [`C_LITERAL`](#c_literal) - Number format for a [`C`] literal floating-point number.
- [`C_STRING`](#c_string) - Number format to parse a [`C`] float from string.
- [`D_LITERAL`](#d_literal) - Number format for a [`D`] literal floating-point number.
- [`D_STRING`](#d_string) - Number format to parse a [`D`] float from string.
- [`ELIXIR_LITERAL`](#elixir_literal) - Number format for an [`Elixir`] literal floating-point number.
- [`ELIXIR_STRING`](#elixir_string) - Number format to parse an [`Elixir`] float from string.
- [`ELM_LITERAL`](#elm_literal) - Number format for an [`Elm`] literal floating-point number.
- [`ELM_STRING`](#elm_string) - Number format to parse an [`Elm`] float from string.
- [`ERLANG_LITERAL`](#erlang_literal) - Number format for an [`Erlang`] literal floating-point number.
- [`ERLANG_STRING`](#erlang_string) - Number format to parse an [`Erlang`] float from string.
- [`FORTRAN_LITERAL`](#fortran_literal) - Number format for a [`FORTRAN`] literal floating-point number.
- [`FORTRAN_STRING`](#fortran_string) - Number format to parse a [`FORTRAN`] float from string.
- [`FSHARP_LITERAL`](#fsharp_literal) - Number format for a [`F#`] literal floating-point number.
- [`FSHARP_STRING`](#fsharp_string) - Number format to parse a [`F#`] float from string.
- [`GAMBITC_LITERAL`](#gambitc_literal) - Number format for a [`Gambit-C`] literal floating-point number.
- [`GAMBITC_STRING`](#gambitc_string) - Number format to parse a [`Gambit-C`] float from string.
- [`GO_LITERAL`](#go_literal) - Number format for a [`Golang`] literal floating-point number.
- [`GO_STRING`](#go_string) - Number format to parse a [`Golang`] float from string.
- [`GUILE_LITERAL`](#guile_literal) - Number format for a [`Guile`] literal floating-point number.
- [`GUILE_STRING`](#guile_string) - Number format to parse a [`Guile`] float from string.
- [`HASKELL_LITERAL`](#haskell_literal) - Number format for a [`Haskell`] literal floating-point number.
- [`HASKELL_STRING`](#haskell_string) - Number format to parse a [`Haskell`] float from string.
- [`JAVASCRIPT_LITERAL`](#javascript_literal) - Number format for a [`Javascript`] literal floating-point number.
- [`JAVASCRIPT_STRING`](#javascript_string) - Number format to parse a [`Javascript`] float from string.
- [`JAVA_LITERAL`](#java_literal) - Number format for a [`Java`] literal floating-point number.
- [`JAVA_STRING`](#java_string) - Number format to parse a [`Java`] float from string.
- [`JSON`](#json) - Number format for a [`JSON`][`JSON-REF`] literal floating-point number.
- [`JULIA_HEX_LITERAL`](#julia_hex_literal) - Number format for a [`Julia`] literal floating-point number.
- [`JULIA_HEX_STRING`](#julia_hex_string) - Number format to parse a [`Julia`] float from string.
- [`JULIA_LITERAL`](#julia_literal) - Number format for a [`Julia`] literal floating-point number.
- [`JULIA_STRING`](#julia_string) - Number format to parse a [`Julia`] float from string.
- [`KAWA_LITERAL`](#kawa_literal) - Number format for a [`Kawa`] literal floating-point number.
- [`KAWA_STRING`](#kawa_string) - Number format to parse a [`Kawa`] float from string.
- [`KOTLIN_LITERAL`](#kotlin_literal) - Number format for a [`Kotlin`] literal floating-point number.
- [`KOTLIN_STRING`](#kotlin_string) - Number format to parse a [`Kotlin`] float from string.
- [`MATLAB_LITERAL`](#matlab_literal) - Number format for an [`Matlab`] literal floating-point number.
- [`MATLAB_STRING`](#matlab_string) - Number format to parse an [`Matlab`] float from string.
- [`MONGODB`](#mongodb) - Number format for a [`MongoDB`] literal floating-point number.
- [`MYSQL`](#mysql) - Number format for a [`MySQL`] literal floating-point number.
- [`OBJECTIVEC_LITERAL`](#objectivec_literal) - Number format for an [`Objective-C`] literal floating-point number.
- [`OBJECTIVEC_STRING`](#objectivec_string) - Number format to parse an [`Objective-C`] float from string.
- [`OCAML_LITERAL`](#ocaml_literal) - Number format for an [`OCaml`] literal floating-point number.
- [`OCAML_STRING`](#ocaml_string) - Number format to parse an [`OCaml`] float from string.
- [`OCTAVE_LITERAL`](#octave_literal) - Number format for an [`Octave`] literal floating-point number.
- [`OCTAVE_STRING`](#octave_string) - Number format to parse an [`Octave`] float from string.
- [`PERL_LITERAL`](#perl_literal) - Number format for a [`Perl`] literal floating-point number.
- [`PERL_STRING`](#perl_string) - Number format to parse a [`Perl`] float from string.
- [`PHP_LITERAL`](#php_literal) - Number format for a [`PHP`] literal floating-point number.
- [`PHP_STRING`](#php_string) - Number format to parse a [`PHP`] float from string.
- [`POSTGRESQL`](#postgresql) - Number format for a [`PostgreSQL`] literal floating-point number.
- [`PYTHON2_LITERAL`](#python2_literal) - Number format for a [`Python2`] literal floating-point number.
- [`PYTHON2_STRING`](#python2_string) - Number format to parse a [`Python2`] float from string.
- [`PYTHON35_LITERAL`](#python35_literal) - Number format for a [`Python3.5`] or lower literal floating-point number.
- [`PYTHON36_LITERAL`](#python36_literal) - Number format for a [`Python3.6`] or higher literal floating-point number.
- [`PYTHON3_LITERAL`](#python3_literal) - Number format for a [`Python3`] literal floating-point number.
- [`PYTHON3_STRING`](#python3_string) - Number format to parse a [`Python3`] float from string.
- [`PYTHON_LITERAL`](#python_literal) - Number format for a [`Python`] literal floating-point number.
- [`PYTHON_STRING`](#python_string) - Number format to parse a [`Python`] float from string.
- [`REASONML_LITERAL`](#reasonml_literal) - Number format for a [`ReasonML`] literal floating-point number.
- [`REASONML_STRING`](#reasonml_string) - Number format to parse a [`ReasonML`] float from string.
- [`RUBY_LITERAL`](#ruby_literal) - Number format for a [`Ruby`] literal floating-point number.
- [`RUBY_OCTAL_LITERAL`](#ruby_octal_literal) - Number format for an octal [`Ruby`] literal floating-point number.
- [`RUBY_STRING`](#ruby_string) - Number format to parse a [`Ruby`] float from string.
- [`RUST_LITERAL`](#rust_literal) - Number format for a [`Rust`] literal floating-point number.
- [`RUST_STRING`](#rust_string) - Number format to parse a [`Rust`] float from string.
- [`R_LITERAL`](#r_literal) - Number format for an [`R`] literal floating-point number.
- [`R_STRING`](#r_string) - Number format to parse an [`R`] float from string.
- [`SAGE_LITERAL`](#sage_literal) - Number format for a [`Sage`] literal floating-point number.
- [`SAGE_STRING`](#sage_string) - Number format to parse a [`Sage`] float from string.
- [`SCALA_LITERAL`](#scala_literal) - Number format for a [`Scala`] literal floating-point number.
- [`SCALA_STRING`](#scala_string) - Number format to parse a [`Scala`] float from string.
- [`SQLITE`](#sqlite) - Number format for a [`SQLite`] literal floating-point number.
- [`SWIFT_LITERAL`](#swift_literal) - Number format for a [`Swift`] literal floating-point number.
- [`SWIFT_STRING`](#swift_string) - Number format to parse a [`Swift`] float from string.
- [`TOML`](#toml) - Number format for a [`TOML`][`TOML-REF`] literal floating-point number.
- [`VB_LITERAL`](#vb_literal) - Number format for a [`Visual Basic`] literal floating-point number.
- [`VB_STRING`](#vb_string) - Number format to parse a [`Visual Basic`] float from string.
- [`XML`](#xml) - Number format for an [`XML`][`XML-REF`] literal floating-point number.
- [`YAML`](#yaml) - Number format for a [`YAML`][`YAML-REF`] literal floating-point number.
- [`ZIG_LITERAL`](#zig_literal) - Number format for a [`Zig`] literal floating-point number.
- [`ZIG_STRING`](#zig_string) - Number format to parse a [`Zig`] float from string.

---

## lexical_util::prebuilt_formats::C11_HEX_LITERAL

*Constant*: `u128`

Number format for a [`C11`] literal hexadecimal floating-point number.

[`C11`]: https://en.cppreference.com/w/c/11



## lexical_util::prebuilt_formats::C11_HEX_STRING

*Constant*: `u128`

Number format for a [`C11`] string hexadecimal floating-point number.

[`C11`]: https://en.cppreference.com/w/c/11



## lexical_util::prebuilt_formats::C11_LITERAL

*Constant*: `u128`

Number format for a [`C11`] literal floating-point number.

[`C11`]: https://en.cppreference.com/w/c/11



## lexical_util::prebuilt_formats::C11_STRING

*Constant*: `u128`

Number format for a [`C11`] string floating-point number.

[`C11`]: https://en.cppreference.com/w/c/11



## lexical_util::prebuilt_formats::C18_HEX_LITERAL

*Constant*: `u128`

Number format for a [`C18`] literal hexadecimal floating-point number.

[`C18`]: https://en.cppreference.com/w/c/17



## lexical_util::prebuilt_formats::C18_HEX_STRING

*Constant*: `u128`

Number format for a [`C18`] string hexadecimal floating-point number.

[`C18`]: https://en.cppreference.com/w/c/17



## lexical_util::prebuilt_formats::C18_LITERAL

*Constant*: `u128`

Number format for a [`C18`] literal floating-point number.

[`C18`]: https://en.cppreference.com/w/c/17



## lexical_util::prebuilt_formats::C18_STRING

*Constant*: `u128`

Number format for a [`C18`] string floating-point number.

[`C18`]: https://en.cppreference.com/w/c/17



## lexical_util::prebuilt_formats::C89_HEX_STRING

*Constant*: `u128`

Number format for a [`C89`] string hexadecimal floating-point number.

[`C89`]: https://en.cppreference.com/w/c



## lexical_util::prebuilt_formats::C89_LITERAL

*Constant*: `u128`

Number format for a [`C89`] literal floating-point number.

[`C89`]: https://en.cppreference.com/w/c



## lexical_util::prebuilt_formats::C89_STRING

*Constant*: `u128`

Number format for a [`C89`] string floating-point number.

[`C89`]: https://en.cppreference.com/w/c



## lexical_util::prebuilt_formats::C90_HEX_STRING

*Constant*: `u128`

Number format for a [`C90`] string hexadecimal floating-point number.

[`C90`]: https://en.cppreference.com/w/c



## lexical_util::prebuilt_formats::C90_LITERAL

*Constant*: `u128`

Number format for a [`C90`] literal floating-point number.

[`C90`]: https://en.cppreference.com/w/c



## lexical_util::prebuilt_formats::C90_STRING

*Constant*: `u128`

Number format for a [`C90`] string floating-point number.

[`C90`]: https://en.cppreference.com/w/c



## lexical_util::prebuilt_formats::C99_HEX_LITERAL

*Constant*: `u128`

Number format for a [`C99`] literal hexadecimal floating-point number.

[`C99`]: https://en.cppreference.com/w/c/99



## lexical_util::prebuilt_formats::C99_HEX_STRING

*Constant*: `u128`

Number format for a [`C99`] string hexadecimal floating-point number.

[`C99`]: https://en.cppreference.com/w/c/99



## lexical_util::prebuilt_formats::C99_LITERAL

*Constant*: `u128`

Number format for a [`C99`] literal floating-point number.

[`C99`]: https://en.cppreference.com/w/c/99



## lexical_util::prebuilt_formats::C99_STRING

*Constant*: `u128`

Number format for a [`C99`] string floating-point number.

[`C99`]: https://en.cppreference.com/w/c/99



## lexical_util::prebuilt_formats::CLOJURE_LITERAL

*Constant*: `u128`

Number format for a [`Clojure`] literal floating-point number.

[`Clojure`]: https://clojure.org/



## lexical_util::prebuilt_formats::CLOJURE_STRING

*Constant*: `u128`

Number format to parse a [`Clojure`] float from string.

[`Clojure`]: https://clojure.org/



## lexical_util::prebuilt_formats::COBOL_LITERAL

*Constant*: `u128`

Number format for a [`Cobol`] literal floating-point number.

[`Cobol`]: https://www.ibm.com/think/topics/cobol



## lexical_util::prebuilt_formats::COBOL_STRING

*Constant*: `u128`

Number format to parse a [`Cobol`] float from string.

[`Cobol`]: https://www.ibm.com/think/topics/cobol



## lexical_util::prebuilt_formats::COFFEESCRIPT_LITERAL

*Constant*: `u128`

Number format for a [`Coffeescript`] literal floating-point number.

[`Coffeescript`]: https://coffeescript.org/



## lexical_util::prebuilt_formats::COFFEESCRIPT_STRING

*Constant*: `u128`

Number format to parse a [`Coffeescript`] float from string.

[`Coffeescript`]: https://coffeescript.org/



## lexical_util::prebuilt_formats::CSHARP1_LITERAL

*Constant*: `u128`

Number format for a [`C#1`] literal floating-point number.

[`C#1`]: https://learn.microsoft.com/en-us/dotnet/csharp/whats-new/csharp-version-history#c-version-12-1



## lexical_util::prebuilt_formats::CSHARP1_STRING

*Constant*: `u128`

Number format to parse a [`C#1`] float from string.

[`C#1`]: https://learn.microsoft.com/en-us/dotnet/csharp/whats-new/csharp-version-history#c-version-12-1



## lexical_util::prebuilt_formats::CSHARP2_LITERAL

*Constant*: `u128`

Number format for a [`C#2`] literal floating-point number.

[`C#2`]: https://learn.microsoft.com/en-us/dotnet/csharp/whats-new/csharp-version-history#c-version-20



## lexical_util::prebuilt_formats::CSHARP2_STRING

*Constant*: `u128`

Number format to parse a [`C#2`] float from string.

[`C#2`]: https://learn.microsoft.com/en-us/dotnet/csharp/whats-new/csharp-version-history#c-version-20



## lexical_util::prebuilt_formats::CSHARP3_LITERAL

*Constant*: `u128`

Number format for a [`C#3`] literal floating-point number.

[`C#3`]: https://learn.microsoft.com/en-us/dotnet/csharp/whats-new/csharp-version-history#c-version-30



## lexical_util::prebuilt_formats::CSHARP3_STRING

*Constant*: `u128`

Number format to parse a [`C#3`] float from string.

[`C#3`]: https://learn.microsoft.com/en-us/dotnet/csharp/whats-new/csharp-version-history#c-version-30



## lexical_util::prebuilt_formats::CSHARP4_LITERAL

*Constant*: `u128`

Number format for a [`C#4`] literal floating-point number.

[`C#4`]: https://learn.microsoft.com/en-us/dotnet/csharp/whats-new/csharp-version-history#c-version-40



## lexical_util::prebuilt_formats::CSHARP4_STRING

*Constant*: `u128`

Number format to parse a [`C#4`] float from string.

[`C#4`]: https://learn.microsoft.com/en-us/dotnet/csharp/whats-new/csharp-version-history#c-version-40



## lexical_util::prebuilt_formats::CSHARP5_LITERAL

*Constant*: `u128`

Number format for a [`C#5`] literal floating-point number.

[`C#5`]: https://learn.microsoft.com/en-us/dotnet/csharp/whats-new/csharp-version-history#c-version-50



## lexical_util::prebuilt_formats::CSHARP5_STRING

*Constant*: `u128`

Number format to parse a [`C#5`] float from string.

[`C#5`]: https://learn.microsoft.com/en-us/dotnet/csharp/whats-new/csharp-version-history#c-version-50



## lexical_util::prebuilt_formats::CSHARP6_LITERAL

*Constant*: `u128`

Number format for a [`C#6`] literal floating-point number.

[`C#6`]: https://learn.microsoft.com/en-us/dotnet/csharp/whats-new/csharp-version-history#c-version-60



## lexical_util::prebuilt_formats::CSHARP6_STRING

*Constant*: `u128`

Number format to parse a [`C#6`] float from string.

[`C#6`]: https://learn.microsoft.com/en-us/dotnet/csharp/whats-new/csharp-version-history#c-version-60



## lexical_util::prebuilt_formats::CSHARP7_LITERAL

*Constant*: `u128`

Number format for a [`C#7`] literal floating-point number.

[`C#7`]: https://learn.microsoft.com/en-us/dotnet/csharp/whats-new/csharp-version-history#c-version-73



## lexical_util::prebuilt_formats::CSHARP7_STRING

*Constant*: `u128`

Number format to parse a [`C#7`] float from string.

[`C#7`]: https://learn.microsoft.com/en-us/dotnet/csharp/whats-new/csharp-version-history#c-version-73



## lexical_util::prebuilt_formats::CSHARP_LITERAL

*Constant*: `u128`

Number format for a [`C#`] literal floating-point number.

[`C#`]: https://learn.microsoft.com/en-us/dotnet/csharp/



## lexical_util::prebuilt_formats::CSHARP_STRING

*Constant*: `u128`

Number format to parse a [`C#`] float from string.

[`C#`]: https://learn.microsoft.com/en-us/dotnet/csharp/



## lexical_util::prebuilt_formats::CXX03_LITERAL

*Constant*: `u128`

Number format for a [`C++03`] literal floating-point number.

[`C++03`]: https://en.wikipedia.org/wiki/C%2B%2B03



## lexical_util::prebuilt_formats::CXX03_STRING

*Constant*: `u128`

Number format for a [`C++03`] string floating-point number.

[`C++03`]: https://en.wikipedia.org/wiki/C%2B%2B03



## lexical_util::prebuilt_formats::CXX11_HEX_STRING

*Constant*: `u128`

Number format for a [`C++11`] string hexadecimal floating-point number.

[`C++11`]: https://en.cppreference.com/w/cpp/11



## lexical_util::prebuilt_formats::CXX11_LITERAL

*Constant*: `u128`

Number format for a [`C++11`] literal floating-point number.

[`C++11`]: https://en.cppreference.com/w/cpp/11



## lexical_util::prebuilt_formats::CXX11_STRING

*Constant*: `u128`

Number format for a [`C++11`] string floating-point number.

[`C++11`]: https://en.cppreference.com/w/cpp/11



## lexical_util::prebuilt_formats::CXX14_HEX_STRING

*Constant*: `u128`

Number format for a [`C++14`] string hexadecimal floating-point number.

[`C++14`]: https://en.cppreference.com/w/cpp/14



## lexical_util::prebuilt_formats::CXX14_LITERAL

*Constant*: `u128`

Number format for a [`C++14`] literal floating-point number.

[`C++14`]: https://en.cppreference.com/w/cpp/14



## lexical_util::prebuilt_formats::CXX14_STRING

*Constant*: `u128`

Number format for a [`C++14`] string floating-point number.

[`C++14`]: https://en.cppreference.com/w/cpp/14



## lexical_util::prebuilt_formats::CXX17_HEX_LITERAL

*Constant*: `u128`

Number format for a [`C++17`] literal hexadecimal floating-point number.

[`C++17`]: https://en.cppreference.com/w/cpp/17



## lexical_util::prebuilt_formats::CXX17_HEX_STRING

*Constant*: `u128`

Number format for a [`C++17`] string hexadecimal floating-point number.

[`C++17`]: https://en.cppreference.com/w/cpp/17



## lexical_util::prebuilt_formats::CXX17_LITERAL

*Constant*: `u128`

Number format for a [`C++17`] literal floating-point number.

[`C++17`]: https://en.cppreference.com/w/cpp/17



## lexical_util::prebuilt_formats::CXX17_STRING

*Constant*: `u128`

Number format for a [`C++17`] string floating-point number.

[`C++17`]: https://en.cppreference.com/w/cpp/17



## lexical_util::prebuilt_formats::CXX20_HEX_LITERAL

*Constant*: `u128`

Number format for a [`C++20`] literal hexadecimal floating-point number.

[`C++20`]: https://en.cppreference.com/w/cpp/20



## lexical_util::prebuilt_formats::CXX20_HEX_STRING

*Constant*: `u128`

Number format for a [`C++20`] string hexadecimal floating-point number.

[`C++20`]: https://en.cppreference.com/w/cpp/20



## lexical_util::prebuilt_formats::CXX20_LITERAL

*Constant*: `u128`

Number format for a [`C++20`] literal floating-point number.

[`C++20`]: https://en.cppreference.com/w/cpp/20



## lexical_util::prebuilt_formats::CXX20_STRING

*Constant*: `u128`

Number format for a [`C++20`] string floating-point number.

[`C++20`]: https://en.cppreference.com/w/cpp/20



## lexical_util::prebuilt_formats::CXX98_LITERAL

*Constant*: `u128`

Number format for a [`C++98`] literal floating-point number.

[`C++98`]: https://en.cppreference.com/w/



## lexical_util::prebuilt_formats::CXX98_STRING

*Constant*: `u128`

Number format for a [`C++98`] string floating-point number.

[`C++98`]: https://en.cppreference.com/w/



## lexical_util::prebuilt_formats::CXX_HEX_LITERAL

*Constant*: `u128`

Number format for a [`C++`] literal hexadecimal floating-point number.

[`C++`]: https://en.cppreference.com/w/



## lexical_util::prebuilt_formats::CXX_HEX_STRING

*Constant*: `u128`

Number format to parse a [`C++`] hexadecimal float from string.

[`C++`]: https://en.cppreference.com/w/



## lexical_util::prebuilt_formats::CXX_LITERAL

*Constant*: `u128`

Number format for a [`C++`] literal floating-point number.

[`C++`]: https://en.cppreference.com/w/



## lexical_util::prebuilt_formats::CXX_STRING

*Constant*: `u128`

Number format to parse a [`C++`] float from string.

[`C++`]: https://en.cppreference.com/w/



## lexical_util::prebuilt_formats::C_HEX_LITERAL

*Constant*: `u128`

Number format for a [`C`] literal hexadecimal floating-point number.

[`C`]: https://en.cppreference.com/w/c



## lexical_util::prebuilt_formats::C_HEX_STRING

*Constant*: `u128`

Number format to parse a [`C`] hexadecimal float from string.

[`C`]: https://en.cppreference.com/w/c



## lexical_util::prebuilt_formats::C_LITERAL

*Constant*: `u128`

Number format for a [`C`] literal floating-point number.

[`C`]: https://en.cppreference.com/w/c



## lexical_util::prebuilt_formats::C_STRING

*Constant*: `u128`

Number format to parse a [`C`] float from string.

[`C`]: https://en.cppreference.com/w/c



## lexical_util::prebuilt_formats::D_LITERAL

*Constant*: `u128`

Number format for a [`D`] literal floating-point number.

[`D`]: https://dlang.org/



## lexical_util::prebuilt_formats::D_STRING

*Constant*: `u128`

Number format to parse a [`D`] float from string.

[`D`]: https://dlang.org/



## lexical_util::prebuilt_formats::ELIXIR_LITERAL

*Constant*: `u128`

Number format for an [`Elixir`] literal floating-point number.

[`Elixir`]: https://elixir-lang.org/



## lexical_util::prebuilt_formats::ELIXIR_STRING

*Constant*: `u128`

Number format to parse an [`Elixir`] float from string.

[`Elixir`]: https://elixir-lang.org/



## lexical_util::prebuilt_formats::ELM_LITERAL

*Constant*: `u128`

Number format for an [`Elm`] literal floating-point number.

[`Elm`]: https://elm-lang.org/



## lexical_util::prebuilt_formats::ELM_STRING

*Constant*: `u128`

Number format to parse an [`Elm`] float from string.

[`Elm`]: https://elm-lang.org/



## lexical_util::prebuilt_formats::ERLANG_LITERAL

*Constant*: `u128`

Number format for an [`Erlang`] literal floating-point number.

[`Erlang`]: https://www.erlang.org/



## lexical_util::prebuilt_formats::ERLANG_STRING

*Constant*: `u128`

Number format to parse an [`Erlang`] float from string.

[`Erlang`]: https://www.erlang.org/



## lexical_util::prebuilt_formats::FORTRAN_LITERAL

*Constant*: `u128`

Number format for a [`FORTRAN`] literal floating-point number.

[`FORTRAN`]: https://fortran-lang.org/



## lexical_util::prebuilt_formats::FORTRAN_STRING

*Constant*: `u128`

Number format to parse a [`FORTRAN`] float from string.

[`FORTRAN`]: https://fortran-lang.org/



## lexical_util::prebuilt_formats::FSHARP_LITERAL

*Constant*: `u128`

Number format for a [`F#`] literal floating-point number.

[`F#`]: https://fsharp.org/



## lexical_util::prebuilt_formats::FSHARP_STRING

*Constant*: `u128`

Number format to parse a [`F#`] float from string.

[`F#`]: https://fsharp.org/



## lexical_util::prebuilt_formats::GAMBITC_LITERAL

*Constant*: `u128`

Number format for a [`Gambit-C`] literal floating-point number.

[`Gambit-C`]: https://gambitscheme.org/



## lexical_util::prebuilt_formats::GAMBITC_STRING

*Constant*: `u128`

Number format to parse a [`Gambit-C`] float from string.

[`Gambit-C`]: https://gambitscheme.org/



## lexical_util::prebuilt_formats::GO_LITERAL

*Constant*: `u128`

Number format for a [`Golang`] literal floating-point number.

[`Golang`]: https://go.dev/



## lexical_util::prebuilt_formats::GO_STRING

*Constant*: `u128`

Number format to parse a [`Golang`] float from string.

[`Golang`]: https://go.dev/



## lexical_util::prebuilt_formats::GUILE_LITERAL

*Constant*: `u128`

Number format for a [`Guile`] literal floating-point number.

[`Guile`]: https://www.gnu.org/software/guile/



## lexical_util::prebuilt_formats::GUILE_STRING

*Constant*: `u128`

Number format to parse a [`Guile`] float from string.

[`Guile`]: https://www.gnu.org/software/guile/



## lexical_util::prebuilt_formats::HASKELL_LITERAL

*Constant*: `u128`

Number format for a [`Haskell`] literal floating-point number.

[`Haskell`]: https://www.haskell.org/



## lexical_util::prebuilt_formats::HASKELL_STRING

*Constant*: `u128`

Number format to parse a [`Haskell`] float from string.

[`Haskell`]: https://www.haskell.org/



## lexical_util::prebuilt_formats::JAVASCRIPT_LITERAL

*Constant*: `u128`

Number format for a [`Javascript`] literal floating-point number.

[`Javascript`]: https://developer.mozilla.org/en-US/docs/Web/JavaScript



## lexical_util::prebuilt_formats::JAVASCRIPT_STRING

*Constant*: `u128`

Number format to parse a [`Javascript`] float from string.

[`Javascript`]: https://developer.mozilla.org/en-US/docs/Web/JavaScript



## lexical_util::prebuilt_formats::JAVA_LITERAL

*Constant*: `u128`

Number format for a [`Java`] literal floating-point number.

[`Java`]: https://www.java.com/en/



## lexical_util::prebuilt_formats::JAVA_STRING

*Constant*: `u128`

Number format to parse a [`Java`] float from string.

[`Java`]: https://www.java.com/en/



## lexical_util::prebuilt_formats::JSON

*Constant*: `u128`

Number format for a [`JSON`][`JSON-REF`] literal floating-point number.

[`JSON-REF`]: https://www.json.org/json-en.html



## lexical_util::prebuilt_formats::JULIA_HEX_LITERAL

*Constant*: `u128`

Number format for a [`Julia`] literal floating-point number.

[`Julia`]: https://julialang.org/



## lexical_util::prebuilt_formats::JULIA_HEX_STRING

*Constant*: `u128`

Number format to parse a [`Julia`] float from string.

[`Julia`]: https://julialang.org/



## lexical_util::prebuilt_formats::JULIA_LITERAL

*Constant*: `u128`

Number format for a [`Julia`] literal floating-point number.

[`Julia`]: https://julialang.org/



## lexical_util::prebuilt_formats::JULIA_STRING

*Constant*: `u128`

Number format to parse a [`Julia`] float from string.

[`Julia`]: https://julialang.org/



## lexical_util::prebuilt_formats::KAWA_LITERAL

*Constant*: `u128`

Number format for a [`Kawa`] literal floating-point number.

[`Kawa`]: https://www.gnu.org/software/kawa/



## lexical_util::prebuilt_formats::KAWA_STRING

*Constant*: `u128`

Number format to parse a [`Kawa`] float from string.

[`Kawa`]: https://www.gnu.org/software/kawa/



## lexical_util::prebuilt_formats::KOTLIN_LITERAL

*Constant*: `u128`

Number format for a [`Kotlin`] literal floating-point number.

[`Kotlin`]: https://kotlinlang.org/



## lexical_util::prebuilt_formats::KOTLIN_STRING

*Constant*: `u128`

Number format to parse a [`Kotlin`] float from string.

[`Kotlin`]: https://kotlinlang.org/



## lexical_util::prebuilt_formats::MATLAB_LITERAL

*Constant*: `u128`

Number format for an [`Matlab`] literal floating-point number.

[`Matlab`]: https://www.mathworks.com/products/matlab.html



## lexical_util::prebuilt_formats::MATLAB_STRING

*Constant*: `u128`

Number format to parse an [`Matlab`] float from string.

[`Matlab`]: https://www.mathworks.com/products/matlab.html



## lexical_util::prebuilt_formats::MONGODB

*Constant*: `u128`

Number format for a [`MongoDB`] literal floating-point number.

[`MongoDB`]: https://www.mongodb.com/



## lexical_util::prebuilt_formats::MYSQL

*Constant*: `u128`

Number format for a [`MySQL`] literal floating-point number.

[`MySQL`]: https://www.mysql.com/



## lexical_util::prebuilt_formats::OBJECTIVEC_LITERAL

*Constant*: `u128`

Number format for an [`Objective-C`] literal floating-point number.

[`Objective-C`]: https://en.wikipedia.org/wiki/Objective-C



## lexical_util::prebuilt_formats::OBJECTIVEC_STRING

*Constant*: `u128`

Number format to parse an [`Objective-C`] float from string.

[`Objective-C`]: https://en.wikipedia.org/wiki/Objective-C



## lexical_util::prebuilt_formats::OCAML_LITERAL

*Constant*: `u128`

Number format for an [`OCaml`] literal floating-point number.

[`OCaml`]: https://ocaml.org/



## lexical_util::prebuilt_formats::OCAML_STRING

*Constant*: `u128`

Number format to parse an [`OCaml`] float from string.

[`OCaml`]: https://ocaml.org/



## lexical_util::prebuilt_formats::OCTAVE_LITERAL

*Constant*: `u128`

Number format for an [`Octave`] literal floating-point number.

[`Octave`]: https://octave.org/



## lexical_util::prebuilt_formats::OCTAVE_STRING

*Constant*: `u128`

Number format to parse an [`Octave`] float from string.

[`Octave`]: https://octave.org/



## lexical_util::prebuilt_formats::PERL_LITERAL

*Constant*: `u128`

Number format for a [`Perl`] literal floating-point number.

[`Perl`]: https://www.perl.org/



## lexical_util::prebuilt_formats::PERL_STRING

*Constant*: `u128`

Number format to parse a [`Perl`] float from string.

[`Perl`]: https://www.perl.org/



## lexical_util::prebuilt_formats::PHP_LITERAL

*Constant*: `u128`

Number format for a [`PHP`] literal floating-point number.

[`PHP`]: https://www.php.net/



## lexical_util::prebuilt_formats::PHP_STRING

*Constant*: `u128`

Number format to parse a [`PHP`] float from string.

[`PHP`]: https://www.php.net/



## lexical_util::prebuilt_formats::POSTGRESQL

*Constant*: `u128`

Number format for a [`PostgreSQL`] literal floating-point number.

[`PostgreSQL`]: https://www.postgresql.org/



## lexical_util::prebuilt_formats::PYTHON2_LITERAL

*Constant*: `u128`

Number format for a [`Python2`] literal floating-point number.

[`Python2`]: https://www.python.org/downloads/release/python-270/



## lexical_util::prebuilt_formats::PYTHON2_STRING

*Constant*: `u128`

Number format to parse a [`Python2`] float from string.

[`Python2`]: https://www.python.org/downloads/release/python-270/



## lexical_util::prebuilt_formats::PYTHON35_LITERAL

*Constant*: `u128`

Number format for a [`Python3.5`] or lower literal floating-point number.

[`Python3.5`]: https://www.python.org/downloads/release/python-350/



## lexical_util::prebuilt_formats::PYTHON36_LITERAL

*Constant*: `u128`

Number format for a [`Python3.6`] or higher literal floating-point number.

[`Python3.6`]: https://www.python.org/downloads/release/python-360/



## lexical_util::prebuilt_formats::PYTHON3_LITERAL

*Constant*: `u128`

Number format for a [`Python3`] literal floating-point number.

[`Python3`]: https://www.python.org/



## lexical_util::prebuilt_formats::PYTHON3_STRING

*Constant*: `u128`

Number format to parse a [`Python3`] float from string.

[`Python3`]: https://www.python.org/



## lexical_util::prebuilt_formats::PYTHON_LITERAL

*Constant*: `u128`

Number format for a [`Python`] literal floating-point number.

[`Python`]: https://www.python.org/



## lexical_util::prebuilt_formats::PYTHON_STRING

*Constant*: `u128`

Number format to parse a [`Python`] float from string.

[`Python`]: https://www.python.org/



## lexical_util::prebuilt_formats::REASONML_LITERAL

*Constant*: `u128`

Number format for a [`ReasonML`] literal floating-point number.

[`ReasonML`]: https://reasonml.github.io/



## lexical_util::prebuilt_formats::REASONML_STRING

*Constant*: `u128`

Number format to parse a [`ReasonML`] float from string.

[`ReasonML`]: https://reasonml.github.io/



## lexical_util::prebuilt_formats::RUBY_LITERAL

*Constant*: `u128`

Number format for a [`Ruby`] literal floating-point number.

[`Ruby`]: https://www.ruby-lang.org/en/



## lexical_util::prebuilt_formats::RUBY_OCTAL_LITERAL

*Constant*: `u128`

Number format for an octal [`Ruby`] literal floating-point number.

[`Ruby`]: https://www.ruby-lang.org/en/



## lexical_util::prebuilt_formats::RUBY_STRING

*Constant*: `u128`

Number format to parse a [`Ruby`] float from string.

[`Ruby`]: https://www.ruby-lang.org/en/



## lexical_util::prebuilt_formats::RUST_LITERAL

*Constant*: `u128`

Number format for a [`Rust`] literal floating-point number.

[`Rust`]: https://www.rust-lang.org/



## lexical_util::prebuilt_formats::RUST_STRING

*Constant*: `u128`

Number format to parse a [`Rust`] float from string.

[`Rust`]: https://www.rust-lang.org/



## lexical_util::prebuilt_formats::R_LITERAL

*Constant*: `u128`

Number format for an [`R`] literal floating-point number.

[`R`]: https://www.r-project.org/



## lexical_util::prebuilt_formats::R_STRING

*Constant*: `u128`

Number format to parse an [`R`] float from string.

[`R`]: https://www.r-project.org/



## lexical_util::prebuilt_formats::SAGE_LITERAL

*Constant*: `u128`

Number format for a [`Sage`] literal floating-point number.

[`Sage`]: https://www.sagemath.org/



## lexical_util::prebuilt_formats::SAGE_STRING

*Constant*: `u128`

Number format to parse a [`Sage`] float from string.

[`Sage`]: https://www.sagemath.org/



## lexical_util::prebuilt_formats::SCALA_LITERAL

*Constant*: `u128`

Number format for a [`Scala`] literal floating-point number.

[`Scala`]: https://www.scala-lang.org/



## lexical_util::prebuilt_formats::SCALA_STRING

*Constant*: `u128`

Number format to parse a [`Scala`] float from string.

[`Scala`]: https://www.scala-lang.org/



## lexical_util::prebuilt_formats::SQLITE

*Constant*: `u128`

Number format for a [`SQLite`] literal floating-point number.

[`SQLite`]: https://www.sqlite.org/



## lexical_util::prebuilt_formats::SWIFT_LITERAL

*Constant*: `u128`

Number format for a [`Swift`] literal floating-point number.

[`Swift`]: https://developer.apple.com/swift/



## lexical_util::prebuilt_formats::SWIFT_STRING

*Constant*: `u128`

Number format to parse a [`Swift`] float from string.

[`Swift`]: https://developer.apple.com/swift/



## lexical_util::prebuilt_formats::TOML

*Constant*: `u128`

Number format for a [`TOML`][`TOML-REF`] literal floating-point number.

[`TOML-REF`]: https://toml.io/en/



## lexical_util::prebuilt_formats::VB_LITERAL

*Constant*: `u128`

Number format for a [`Visual Basic`] literal floating-point number.

[`Visual Basic`]: https://learn.microsoft.com/en-us/dotnet/visual-basic/



## lexical_util::prebuilt_formats::VB_STRING

*Constant*: `u128`

Number format to parse a [`Visual Basic`] float from string.

[`Visual Basic`]: https://learn.microsoft.com/en-us/dotnet/visual-basic/



## lexical_util::prebuilt_formats::XML

*Constant*: `u128`

Number format for an [`XML`][`XML-REF`] literal floating-point number.

[`XML-REF`]: https://en.wikipedia.org/wiki/XML



## lexical_util::prebuilt_formats::YAML

*Constant*: `u128`

Number format for a [`YAML`][`YAML-REF`] literal floating-point number.

[`YAML-REF`]: https://yaml.org/



## lexical_util::prebuilt_formats::ZIG_LITERAL

*Constant*: `u128`

Number format for a [`Zig`] literal floating-point number.

[`Zig`]: https://ziglang.org/



## lexical_util::prebuilt_formats::ZIG_STRING

*Constant*: `u128`

Number format to parse a [`Zig`] float from string.

[`Zig`]: https://ziglang.org/



