**toml_parser > error**

# Module: error

## Contents

**Structs**

- [`ParseError`](#parseerror)

**Enums**

- [`Expected`](#expected)

**Traits**

- [`ErrorSink`](#errorsink)

---

## toml_parser::error::ErrorSink

*Trait*

**Methods:**

- `report_error`



## toml_parser::error::Expected

*Enum*

**Variants:**
- `Literal(&'static str)`
- `Description(&'static str)`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## toml_parser::error::ParseError

*Struct*

**Methods:**

- `fn new<impl Into<ErrorStr>>(description: impl Trait) -> Self`
- `fn with_context(self: Self, context: Span) -> Self`
- `fn with_expected(self: Self, expected: &'static [Expected]) -> Self`
- `fn with_unexpected(self: Self, unexpected: Span) -> Self`
- `fn context(self: &Self) -> Option<Span>`
- `fn description(self: &Self) -> &str`
- `fn expected(self: &Self) -> Option<&'static [Expected]>`
- `fn unexpected(self: &Self) -> Option<Span>`

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



