**wgsl_parse > error**

# Module: error

## Contents

**Structs**

- [`Error`](#error) - WGSL parse error.
- [`ErrorWithSource`](#errorwithsource) - A wrapper type that implements `Display` and prints a user-friendly error snippet.

**Enums**

- [`ErrorKind`](#errorkind) - WGSL parse error kind.
- [`ParseError`](#parseerror)

---

## wgsl_parse::error::Error

*Struct*

WGSL parse error.

This error can be pretty-printed with the source snippet with [`Error::with_source`]

**Fields:**
- `error: ErrorKind`
- `span: crate::span::Span`

**Methods:**

- `fn with_source(self: Self, source: Cow<str>) -> ErrorWithSource` - Returns an [`ErrorWithSource`], a wrapper type that implements `Display` and prints

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(err: lalrpop_util::ParseError<usize, crate::lexer::Token, (usize, ParseError, usize)>) -> Self`



## wgsl_parse::error::ErrorKind

*Enum*

WGSL parse error kind.

**Variants:**
- `InvalidToken`
- `ReservedWord(String)`
- `UnexpectedToken{ token: String, expected: Vec<String> }`
- `UnexpectedEof{ expected: Vec<String> }`
- `ExtraToken(String)`
- `DiagnosticSeverity`
- `Attribute(&'static str, &'static str)`
- `VarTemplate(&'static str)`
- `MixedBinaryOperators(crate::BinaryOperator, crate::BinaryOperator)`
- `UnsupportedExtension(&'static str)`
- `InvalidDeclaration(crate::DeclarationKind, &'static str)`

**Traits:** Error

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## wgsl_parse::error::ErrorWithSource

*Struct*

A wrapper type that implements `Display` and prints a user-friendly error snippet.

**Generic Parameters:**
- 's

**Fields:**
- `error: Error`
- `source: std::borrow::Cow<'s, str>`

**Methods:**

- `fn new(error: Error, source: Cow<'s, str>) -> Self`

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgsl_parse::error::ParseError

*Enum*

**Variants:**
- `LexerError`
- `ReservedWord(String)`
- `DiagnosticSeverity`
- `Attribute(&'static str, &'static str)`
- `VarTemplate(&'static str)`
- `MixedBinaryOperators(crate::BinaryOperator, crate::BinaryOperator)`
- `UnsupportedExtension(&'static str)`
- `InvalidDeclaration(crate::DeclarationKind, &'static str)`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`



