**lexical_util > options**

# Module: options

## Contents

**Traits**

- [`ParseOptions`](#parseoptions) - Shared trait for all parser options.
- [`WriteOptions`](#writeoptions) - Shared trait for all writer options.

**Constants**

- [`CLOJURE_LITERAL`](#clojure_literal) - A `Clojure` (Lisp) literal number (uses default options).
- [`CLOJURE_STRING_INF`](#clojure_string_inf) - A `Clojure` string short infinity (`Infinity`).
- [`CLOJURE_STRING_INFINITY`](#clojure_string_infinity) - A `Clojure` string long infinity (`Infinity`).
- [`COBOL`](#cobol) - A `COBOL` literal number (uses default options).
- [`COFFEESCRIPT_INF`](#coffeescript_inf) - A `CoffeeScript` string short infinity (`Infinity`).
- [`COFFEESCRIPT_INFINITY`](#coffeescript_infinity) - A `CoffeeScript` string long infinity (`Infinity`).
- [`CSHARP_LITERAL`](#csharp_literal) - A `C#` literal number (uses default options).
- [`CSHARP_STRING_INF`](#csharp_string_inf) - A `C#` string short infinity (`Infinity`).
- [`CSHARP_STRING_INFINITY`](#csharp_string_infinity) - A `C#` string long infinity (`Infinity`).
- [`CXX_LITERAL_INF`](#cxx_literal_inf) - A `C++` literal short infinity (`INFINITY`).
- [`CXX_LITERAL_INFINITY`](#cxx_literal_infinity) - A `C++` literal long infinity (`INFINITY`).
- [`CXX_LITERAL_NAN`](#cxx_literal_nan) - A `C++` literal NaN (`NAN`).
- [`C_LITERAL_INF`](#c_literal_inf) - A `C` literal short infinity (`INFINITY`).
- [`C_LITERAL_INFINITY`](#c_literal_infinity) - A `C` literal long infinity (`INFINITY`).
- [`C_LITERAL_NAN`](#c_literal_nan) - A `C` literal NaN (`NAN`).
- [`D_LITERAL`](#d_literal) - A `D-Lang` literal number (uses default options).
- [`ELIXIR`](#elixir) - An `Elixir` number (uses default options).
- [`ELM_LITERAL`](#elm_literal) - An `Elm` literal number (uses default options).
- [`ELM_STRING_INF`](#elm_string_inf) - An `Elm` string short infinity (`Infinity`).
- [`ELM_STRING_INFINITY`](#elm_string_infinity) - An `Elm` string long infinity (`Infinity`).
- [`ELM_STRING_NAN`](#elm_string_nan) - An `Elm` strong NaN (uses default options).
- [`ERLANG_LITERAL_NAN`](#erlang_literal_nan) - An `Erlang` literal NaN (`nan`).
- [`ERLANG_STRING`](#erlang_string) - An `Erlang` string number (uses default options).
- [`FORTRAN_LITERAL`](#fortran_literal) - A `FORTRAN` literal number (uses default options).
- [`FSHARP_LITERAL_INF`](#fsharp_literal_inf) - An `F#` literal short infinity (`infinity`).
- [`FSHARP_LITERAL_INFINITY`](#fsharp_literal_infinity) - An `F#` literal long infinity (`infinity`).
- [`FSHARP_LITERAL_NAN`](#fsharp_literal_nan) - An `F#` literal NaN (`nan`).
- [`GAMBITC`](#gambitc) - A `Gambit-C` (Lisp) literal number (uses default options).
- [`GO_LITERAL`](#go_literal) - A `Golang` literal number (uses default options).
- [`GUILE`](#guile) - A `Guile` (Lisp) literal number (uses default options).
- [`HASKELL_LITERAL`](#haskell_literal) - A `Haskell` literal number (uses default options).
- [`HASKELL_STRING_INF`](#haskell_string_inf) - A `Haskell` string short infinity (`Infinity`).
- [`HASKELL_STRING_INFINITY`](#haskell_string_infinity) - A `Haskell` string long infinity (`Infinity`).
- [`JAVASCRIPT_INF`](#javascript_inf) - A `JavaScript` string short infinity (`Infinity`).
- [`JAVASCRIPT_INFINITY`](#javascript_infinity) - A `JavaScript` string long infinity (`Infinity`).
- [`JAVA_LITERAL`](#java_literal) - A `Java` literal number (uses default options).
- [`JAVA_STRING_INF`](#java_string_inf) - A `Java` string short infinity (`Infinity`).
- [`JAVA_STRING_INFINITY`](#java_string_infinity) - A `Java` string long infinity (`Infinity`).
- [`JSON`](#json) - A `JSON` number (uses default options).
- [`JULIA_LITERAL_INF`](#julia_literal_inf) - A `Julia` string short infinity (`Inf`).
- [`JULIA_LITERAL_INFINITY`](#julia_literal_infinity) - A `Julia` string long infinity (`Inf`).
- [`KAWA`](#kawa) - A `Kawa` (Lisp) literal number (uses default options).
- [`KOTLIN_LITERAL`](#kotlin_literal) - A `Kotlin` literal number (uses default options).
- [`KOTLIN_STRING_INF`](#kotlin_string_inf) - A `Kotlin` string short infinity (`Infinity`).
- [`KOTLIN_STRING_INFINITY`](#kotlin_string_infinity) - A `Kotlin` string long infinity (`Infinity`).
- [`MATLAB_LITERAL_INF`](#matlab_literal_inf) - A `MATLAB` literal short infinity (`inf`).
- [`MATLAB_LITERAL_INFINITY`](#matlab_literal_infinity) - A `MATLAB` literal long infinity (`Inf`).
- [`MONGODB_INF`](#mongodb_inf) - A `MongoDB` short infinity (`Infinity`).
- [`MONGODB_INFINITY`](#mongodb_infinity) - A `MongoDB` long infinity (`Infinity`).
- [`MYSQL`](#mysql) - A `MySQL` number (uses default options).
- [`OBJECTIVEC`](#objectivec) - An `Objective-C` number (uses default options).
- [`OCAML_LITERAL_INF`](#ocaml_literal_inf) - An `OCAML` literal short infinity (`infinity`).
- [`OCAML_LITERAL_INFINITY`](#ocaml_literal_infinity) - An `OCAML` literal long infinity (`infinity`).
- [`OCAML_LITERAL_NAN`](#ocaml_literal_nan) - An `OCAML` literal NaN (`nan`).
- [`PERL_LITERAL`](#perl_literal) - A `Perl` literal literal (uses default options).
- [`PHP_LITERAL_INF`](#php_literal_inf) - A `PHP` literal short infinity (`INF`).
- [`PHP_LITERAL_INFINITY`](#php_literal_infinity) - A `PHP` literal long infinity (`INF`).
- [`PHP_LITERAL_NAN`](#php_literal_nan) - A `PHP` literal NaN (`NAN`).
- [`POSTGRESQL`](#postgresql) - A `PostgreSQL` number (uses default options).
- [`PYTHON_LITERAL`](#python_literal) - A `Python` literal number (uses default options).
- [`REASONML_LITERAL_INF`](#reasonml_literal_inf) - A `ReasonML` literal short infinity (`infinity`).
- [`REASONML_LITERAL_INFINITY`](#reasonml_literal_infinity) - A `ReasonML` literal long infinity (`infinity`).
- [`REASONML_LITERAL_NAN`](#reasonml_literal_nan) - A `ReasonML` literal NaN (`nan`).
- [`RUBY_LITERAL_INF`](#ruby_literal_inf) - A `Ruby` literal short infinity (`Infinity`).
- [`RUBY_LITERAL_NAN`](#ruby_literal_nan) - A `Ruby` literal NaN (`NaN`).
- [`RUBY_STRING_NONE`](#ruby_string_none) - A `Ruby` string (uses default options).
- [`RUST_LITERAL`](#rust_literal) - A `Rust` literal number (uses default options).
- [`R_LITERAL_INF`](#r_literal_inf) - An `R` literal short infinity (`Inf`).
- [`R_LITERAL_INFINITY`](#r_literal_infinity) - An `R` literal long infinity (`Inf`).
- [`SAGE_LITERAL_INF`](#sage_literal_inf) - A `SageMath` literal short infinity (`infinity`).
- [`SAGE_LITERAL_INFINITY`](#sage_literal_infinity) - A `SageMath` literal long infinity (`Infinity`).
- [`SCALA_LITERAL`](#scala_literal) - A `Scala` literal number (uses default options).
- [`SCALA_STRING_INF`](#scala_string_inf) - A `Scala` string short infinity (`Infinity`).
- [`SCALA_STRING_INFINITY`](#scala_string_infinity) - A `Scala` string long infinity (`Infinity`).
- [`SQLITE`](#sqlite) - A `SQLite` number (uses default options).
- [`SWIFT_LITERAL`](#swift_literal) - A `Swift` literal number (uses default options).
- [`TOML`](#toml) - A `TOML` number (uses default options).
- [`VB_LITERAL`](#vb_literal) - A `Visual Basic` literal number (uses default options)
- [`VB_STRING_INF`](#vb_string_inf) - A `Visual Basic` short string infinity (uses default options)
- [`VB_STRING_INFINITY`](#vb_string_infinity) - A `Visual Basic` long string number (uses default options)
- [`XML_INF`](#xml_inf) - An `XML` short infinity (uses default options).
- [`XML_INFINITY`](#xml_infinity) - An `XML` short infinity (uses default options).
- [`YAML`](#yaml) - A `YAML` number (uses default options).
- [`ZIG_LITERAL`](#zig_literal) - A `Zig` literal number (uses default options).

---

## lexical_util::options::CLOJURE_LITERAL

*Constant*: `Option<&[u8]>`

A `Clojure` (Lisp) literal number (uses default options).



## lexical_util::options::CLOJURE_STRING_INF

*Constant*: `Option<&[u8]>`

A `Clojure` string short infinity (`Infinity`).



## lexical_util::options::CLOJURE_STRING_INFINITY

*Constant*: `Option<&[u8]>`

A `Clojure` string long infinity (`Infinity`).



## lexical_util::options::COBOL

*Constant*: `Option<&[u8]>`

A `COBOL` literal number (uses default options).



## lexical_util::options::COFFEESCRIPT_INF

*Constant*: `Option<&[u8]>`

A `CoffeeScript` string short infinity (`Infinity`).



## lexical_util::options::COFFEESCRIPT_INFINITY

*Constant*: `Option<&[u8]>`

A `CoffeeScript` string long infinity (`Infinity`).



## lexical_util::options::CSHARP_LITERAL

*Constant*: `Option<&[u8]>`

A `C#` literal number (uses default options).



## lexical_util::options::CSHARP_STRING_INF

*Constant*: `Option<&[u8]>`

A `C#` string short infinity (`Infinity`).



## lexical_util::options::CSHARP_STRING_INFINITY

*Constant*: `Option<&[u8]>`

A `C#` string long infinity (`Infinity`).



## lexical_util::options::CXX_LITERAL_INF

*Constant*: `Option<&[u8]>`

A `C++` literal short infinity (`INFINITY`).



## lexical_util::options::CXX_LITERAL_INFINITY

*Constant*: `Option<&[u8]>`

A `C++` literal long infinity (`INFINITY`).



## lexical_util::options::CXX_LITERAL_NAN

*Constant*: `Option<&[u8]>`

A `C++` literal NaN (`NAN`).



## lexical_util::options::C_LITERAL_INF

*Constant*: `Option<&[u8]>`

A `C` literal short infinity (`INFINITY`).



## lexical_util::options::C_LITERAL_INFINITY

*Constant*: `Option<&[u8]>`

A `C` literal long infinity (`INFINITY`).



## lexical_util::options::C_LITERAL_NAN

*Constant*: `Option<&[u8]>`

A `C` literal NaN (`NAN`).



## lexical_util::options::D_LITERAL

*Constant*: `Option<&[u8]>`

A `D-Lang` literal number (uses default options).



## lexical_util::options::ELIXIR

*Constant*: `Option<&[u8]>`

An `Elixir` number (uses default options).



## lexical_util::options::ELM_LITERAL

*Constant*: `Option<&[u8]>`

An `Elm` literal number (uses default options).



## lexical_util::options::ELM_STRING_INF

*Constant*: `Option<&[u8]>`

An `Elm` string short infinity (`Infinity`).



## lexical_util::options::ELM_STRING_INFINITY

*Constant*: `Option<&[u8]>`

An `Elm` string long infinity (`Infinity`).



## lexical_util::options::ELM_STRING_NAN

*Constant*: `Option<&[u8]>`

An `Elm` strong NaN (uses default options).



## lexical_util::options::ERLANG_LITERAL_NAN

*Constant*: `Option<&[u8]>`

An `Erlang` literal NaN (`nan`).



## lexical_util::options::ERLANG_STRING

*Constant*: `Option<&[u8]>`

An `Erlang` string number (uses default options).



## lexical_util::options::FORTRAN_LITERAL

*Constant*: `Option<&[u8]>`

A `FORTRAN` literal number (uses default options).



## lexical_util::options::FSHARP_LITERAL_INF

*Constant*: `Option<&[u8]>`

An `F#` literal short infinity (`infinity`).



## lexical_util::options::FSHARP_LITERAL_INFINITY

*Constant*: `Option<&[u8]>`

An `F#` literal long infinity (`infinity`).



## lexical_util::options::FSHARP_LITERAL_NAN

*Constant*: `Option<&[u8]>`

An `F#` literal NaN (`nan`).



## lexical_util::options::GAMBITC

*Constant*: `Option<&[u8]>`

A `Gambit-C` (Lisp) literal number (uses default options).



## lexical_util::options::GO_LITERAL

*Constant*: `Option<&[u8]>`

A `Golang` literal number (uses default options).



## lexical_util::options::GUILE

*Constant*: `Option<&[u8]>`

A `Guile` (Lisp) literal number (uses default options).



## lexical_util::options::HASKELL_LITERAL

*Constant*: `Option<&[u8]>`

A `Haskell` literal number (uses default options).



## lexical_util::options::HASKELL_STRING_INF

*Constant*: `Option<&[u8]>`

A `Haskell` string short infinity (`Infinity`).



## lexical_util::options::HASKELL_STRING_INFINITY

*Constant*: `Option<&[u8]>`

A `Haskell` string long infinity (`Infinity`).



## lexical_util::options::JAVASCRIPT_INF

*Constant*: `Option<&[u8]>`

A `JavaScript` string short infinity (`Infinity`).



## lexical_util::options::JAVASCRIPT_INFINITY

*Constant*: `Option<&[u8]>`

A `JavaScript` string long infinity (`Infinity`).



## lexical_util::options::JAVA_LITERAL

*Constant*: `Option<&[u8]>`

A `Java` literal number (uses default options).



## lexical_util::options::JAVA_STRING_INF

*Constant*: `Option<&[u8]>`

A `Java` string short infinity (`Infinity`).



## lexical_util::options::JAVA_STRING_INFINITY

*Constant*: `Option<&[u8]>`

A `Java` string long infinity (`Infinity`).



## lexical_util::options::JSON

*Constant*: `Option<&[u8]>`

A `JSON` number (uses default options).



## lexical_util::options::JULIA_LITERAL_INF

*Constant*: `Option<&[u8]>`

A `Julia` string short infinity (`Inf`).



## lexical_util::options::JULIA_LITERAL_INFINITY

*Constant*: `Option<&[u8]>`

A `Julia` string long infinity (`Inf`).



## lexical_util::options::KAWA

*Constant*: `Option<&[u8]>`

A `Kawa` (Lisp) literal number (uses default options).



## lexical_util::options::KOTLIN_LITERAL

*Constant*: `Option<&[u8]>`

A `Kotlin` literal number (uses default options).



## lexical_util::options::KOTLIN_STRING_INF

*Constant*: `Option<&[u8]>`

A `Kotlin` string short infinity (`Infinity`).



## lexical_util::options::KOTLIN_STRING_INFINITY

*Constant*: `Option<&[u8]>`

A `Kotlin` string long infinity (`Infinity`).



## lexical_util::options::MATLAB_LITERAL_INF

*Constant*: `Option<&[u8]>`

A `MATLAB` literal short infinity (`inf`).



## lexical_util::options::MATLAB_LITERAL_INFINITY

*Constant*: `Option<&[u8]>`

A `MATLAB` literal long infinity (`Inf`).



## lexical_util::options::MONGODB_INF

*Constant*: `Option<&[u8]>`

A `MongoDB` short infinity (`Infinity`).



## lexical_util::options::MONGODB_INFINITY

*Constant*: `Option<&[u8]>`

A `MongoDB` long infinity (`Infinity`).



## lexical_util::options::MYSQL

*Constant*: `Option<&[u8]>`

A `MySQL` number (uses default options).



## lexical_util::options::OBJECTIVEC

*Constant*: `Option<&[u8]>`

An `Objective-C` number (uses default options).



## lexical_util::options::OCAML_LITERAL_INF

*Constant*: `Option<&[u8]>`

An `OCAML` literal short infinity (`infinity`).



## lexical_util::options::OCAML_LITERAL_INFINITY

*Constant*: `Option<&[u8]>`

An `OCAML` literal long infinity (`infinity`).



## lexical_util::options::OCAML_LITERAL_NAN

*Constant*: `Option<&[u8]>`

An `OCAML` literal NaN (`nan`).



## lexical_util::options::PERL_LITERAL

*Constant*: `Option<&[u8]>`

A `Perl` literal literal (uses default options).



## lexical_util::options::PHP_LITERAL_INF

*Constant*: `Option<&[u8]>`

A `PHP` literal short infinity (`INF`).



## lexical_util::options::PHP_LITERAL_INFINITY

*Constant*: `Option<&[u8]>`

A `PHP` literal long infinity (`INF`).



## lexical_util::options::PHP_LITERAL_NAN

*Constant*: `Option<&[u8]>`

A `PHP` literal NaN (`NAN`).



## lexical_util::options::POSTGRESQL

*Constant*: `Option<&[u8]>`

A `PostgreSQL` number (uses default options).



## lexical_util::options::PYTHON_LITERAL

*Constant*: `Option<&[u8]>`

A `Python` literal number (uses default options).



## lexical_util::options::ParseOptions

*Trait*

Shared trait for all parser options.

**Methods:**

- `is_valid`: Determine if the options are valid.



## lexical_util::options::REASONML_LITERAL_INF

*Constant*: `Option<&[u8]>`

A `ReasonML` literal short infinity (`infinity`).



## lexical_util::options::REASONML_LITERAL_INFINITY

*Constant*: `Option<&[u8]>`

A `ReasonML` literal long infinity (`infinity`).



## lexical_util::options::REASONML_LITERAL_NAN

*Constant*: `Option<&[u8]>`

A `ReasonML` literal NaN (`nan`).



## lexical_util::options::RUBY_LITERAL_INF

*Constant*: `Option<&[u8]>`

A `Ruby` literal short infinity (`Infinity`).



## lexical_util::options::RUBY_LITERAL_NAN

*Constant*: `Option<&[u8]>`

A `Ruby` literal NaN (`NaN`).



## lexical_util::options::RUBY_STRING_NONE

*Constant*: `Option<&[u8]>`

A `Ruby` string (uses default options).



## lexical_util::options::RUST_LITERAL

*Constant*: `Option<&[u8]>`

A `Rust` literal number (uses default options).



## lexical_util::options::R_LITERAL_INF

*Constant*: `Option<&[u8]>`

An `R` literal short infinity (`Inf`).



## lexical_util::options::R_LITERAL_INFINITY

*Constant*: `Option<&[u8]>`

An `R` literal long infinity (`Inf`).



## lexical_util::options::SAGE_LITERAL_INF

*Constant*: `Option<&[u8]>`

A `SageMath` literal short infinity (`infinity`).



## lexical_util::options::SAGE_LITERAL_INFINITY

*Constant*: `Option<&[u8]>`

A `SageMath` literal long infinity (`Infinity`).



## lexical_util::options::SCALA_LITERAL

*Constant*: `Option<&[u8]>`

A `Scala` literal number (uses default options).



## lexical_util::options::SCALA_STRING_INF

*Constant*: `Option<&[u8]>`

A `Scala` string short infinity (`Infinity`).



## lexical_util::options::SCALA_STRING_INFINITY

*Constant*: `Option<&[u8]>`

A `Scala` string long infinity (`Infinity`).



## lexical_util::options::SQLITE

*Constant*: `Option<&[u8]>`

A `SQLite` number (uses default options).



## lexical_util::options::SWIFT_LITERAL

*Constant*: `Option<&[u8]>`

A `Swift` literal number (uses default options).



## lexical_util::options::TOML

*Constant*: `Option<&[u8]>`

A `TOML` number (uses default options).



## lexical_util::options::VB_LITERAL

*Constant*: `Option<&[u8]>`

A `Visual Basic` literal number (uses default options)



## lexical_util::options::VB_STRING_INF

*Constant*: `Option<&[u8]>`

A `Visual Basic` short string infinity (uses default options)



## lexical_util::options::VB_STRING_INFINITY

*Constant*: `Option<&[u8]>`

A `Visual Basic` long string number (uses default options)



## lexical_util::options::WriteOptions

*Trait*

Shared trait for all writer options.

**Methods:**

- `is_valid`: Determine if the options are valid.
- `buffer_size`: Get an upper bound on the required buffer size.



## lexical_util::options::XML_INF

*Constant*: `Option<&[u8]>`

An `XML` short infinity (uses default options).



## lexical_util::options::XML_INFINITY

*Constant*: `Option<&[u8]>`

An `XML` short infinity (uses default options).



## lexical_util::options::YAML

*Constant*: `Option<&[u8]>`

A `YAML` number (uses default options).



## lexical_util::options::ZIG_LITERAL

*Constant*: `Option<&[u8]>`

A `Zig` literal number (uses default options).



