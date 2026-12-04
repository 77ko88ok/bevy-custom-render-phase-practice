**toml_parser > parser > event**

# Module: parser::event

## Contents

**Structs**

- [`Event`](#event)
- [`RecursionGuard`](#recursionguard)
- [`ValidateWhitespace`](#validatewhitespace) - Centralize validation for all whitespace-like content

**Enums**

- [`EventKind`](#eventkind)

**Traits**

- [`EventReceiver`](#eventreceiver)

---

## toml_parser::parser::event::Event

*Struct*

**Methods:**

- `fn new_unchecked(kind: EventKind, encoding: Option<Encoding>, span: Span) -> Self`
- `fn kind(self: &Self) -> EventKind`
- `fn encoding(self: &Self) -> Option<Encoding>`
- `fn span(self: &Self) -> Span`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SourceIndex**
  - `fn get<'i>(self: Self, source: &Source<'i>) -> Option<Raw<'i>>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## toml_parser::parser::event::EventKind

*Enum*

**Variants:**
- `StdTableOpen`
- `StdTableClose`
- `ArrayTableOpen`
- `ArrayTableClose`
- `InlineTableOpen`
- `InlineTableClose`
- `ArrayOpen`
- `ArrayClose`
- `SimpleKey`
- `KeySep`
- `KeyValSep`
- `Scalar`
- `ValueSep`
- `Whitespace`
- `Comment`
- `Newline`
- `Error`

**Methods:**

- `fn description(self: &Self) -> &'static str`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## toml_parser::parser::event::EventReceiver

*Trait*

**Methods:**

- `std_table_open`
- `std_table_close`
- `array_table_open`
- `array_table_close`
- `inline_table_open`: Returns if entering the inline table is allowed
- `inline_table_close`
- `array_open`: Returns if entering the array is allowed
- `array_close`
- `simple_key`
- `key_sep`
- `key_val_sep`
- `scalar`
- `value_sep`
- `whitespace`
- `comment`
- `newline`
- `error`



## toml_parser::parser::event::RecursionGuard

*Struct*

**Generic Parameters:**
- 'r

**Methods:**

- `fn new(receiver: &'r  mut dyn EventReceiver, max_depth: u32) -> Self`

**Trait Implementations:**

- **EventReceiver**
  - `fn std_table_open(self: & mut Self, span: Span, error: & mut dyn ErrorSink)`
  - `fn std_table_close(self: & mut Self, span: Span, error: & mut dyn ErrorSink)`
  - `fn array_table_open(self: & mut Self, span: Span, error: & mut dyn ErrorSink)`
  - `fn array_table_close(self: & mut Self, span: Span, error: & mut dyn ErrorSink)`
  - `fn inline_table_open(self: & mut Self, span: Span, error: & mut dyn ErrorSink) -> bool`
  - `fn inline_table_close(self: & mut Self, span: Span, error: & mut dyn ErrorSink)`
  - `fn array_open(self: & mut Self, span: Span, error: & mut dyn ErrorSink) -> bool`
  - `fn array_close(self: & mut Self, span: Span, error: & mut dyn ErrorSink)`
  - `fn simple_key(self: & mut Self, span: Span, encoding: Option<Encoding>, error: & mut dyn ErrorSink)`
  - `fn key_sep(self: & mut Self, span: Span, error: & mut dyn ErrorSink)`
  - `fn key_val_sep(self: & mut Self, span: Span, error: & mut dyn ErrorSink)`
  - `fn scalar(self: & mut Self, span: Span, encoding: Option<Encoding>, error: & mut dyn ErrorSink)`
  - `fn value_sep(self: & mut Self, span: Span, error: & mut dyn ErrorSink)`
  - `fn whitespace(self: & mut Self, span: Span, error: & mut dyn ErrorSink)`
  - `fn comment(self: & mut Self, span: Span, error: & mut dyn ErrorSink)`
  - `fn newline(self: & mut Self, span: Span, error: & mut dyn ErrorSink)`
  - `fn error(self: & mut Self, span: Span, error: & mut dyn ErrorSink)`



## toml_parser::parser::event::ValidateWhitespace

*Struct*

Centralize validation for all whitespace-like content

**Generic Parameters:**
- 'r
- 's

**Methods:**

- `fn new(receiver: &'r  mut dyn EventReceiver, source: Source<'s>) -> Self`

**Trait Implementations:**

- **EventReceiver**
  - `fn std_table_open(self: & mut Self, span: Span, error: & mut dyn ErrorSink)`
  - `fn std_table_close(self: & mut Self, span: Span, error: & mut dyn ErrorSink)`
  - `fn array_table_open(self: & mut Self, span: Span, error: & mut dyn ErrorSink)`
  - `fn array_table_close(self: & mut Self, span: Span, error: & mut dyn ErrorSink)`
  - `fn inline_table_open(self: & mut Self, span: Span, error: & mut dyn ErrorSink) -> bool`
  - `fn inline_table_close(self: & mut Self, span: Span, error: & mut dyn ErrorSink)`
  - `fn array_open(self: & mut Self, span: Span, error: & mut dyn ErrorSink) -> bool`
  - `fn array_close(self: & mut Self, span: Span, error: & mut dyn ErrorSink)`
  - `fn simple_key(self: & mut Self, span: Span, encoding: Option<Encoding>, error: & mut dyn ErrorSink)`
  - `fn key_sep(self: & mut Self, span: Span, error: & mut dyn ErrorSink)`
  - `fn key_val_sep(self: & mut Self, span: Span, error: & mut dyn ErrorSink)`
  - `fn scalar(self: & mut Self, span: Span, encoding: Option<Encoding>, error: & mut dyn ErrorSink)`
  - `fn value_sep(self: & mut Self, span: Span, error: & mut dyn ErrorSink)`
  - `fn whitespace(self: & mut Self, span: Span, error: & mut dyn ErrorSink)`
  - `fn comment(self: & mut Self, span: Span, error: & mut dyn ErrorSink)`
  - `fn newline(self: & mut Self, span: Span, error: & mut dyn ErrorSink)`
  - `fn error(self: & mut Self, span: Span, error: & mut dyn ErrorSink)`



