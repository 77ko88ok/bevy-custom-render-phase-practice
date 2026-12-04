**nu_ansi_term > ansi**

# Module: ansi

## Contents

**Structs**

- [`Infix`](#infix) - Like `AnsiString`, but only displays the difference between two
- [`Prefix`](#prefix) - Like `AnsiString`, but only displays the style prefix.
- [`Suffix`](#suffix) - Like `AnsiString`, but only displays the style suffix.

**Statics**

- [`RESET`](#reset) - The code to send to reset all styles and return to `Style::default()`.

---

## nu_ansi_term::ansi::Infix

*Struct*

Like `AnsiString`, but only displays the difference between two
styles.

This type implements the `Display` trait, meaning it can be written to a
`std::fmt` formatting without doing any extra allocation, and written to a
string with the `.to_string()` method. For examples, see
[`Style::infix`](struct.Style.html#method.infix).

**Tuple Struct**: `()`

**Traits:** Copy

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## nu_ansi_term::ansi::Prefix

*Struct*

Like `AnsiString`, but only displays the style prefix.

This type implements the `Display` trait, meaning it can be written to a
`std::fmt` formatting without doing any extra allocation, and written to a
string with the `.to_string()` method. For examples, see
[`Style::prefix`](struct.Style.html#method.prefix).

**Tuple Struct**: `()`

**Traits:** Copy

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## nu_ansi_term::ansi::RESET

*Static*

The code to send to reset all styles and return to `Style::default()`.

```rust
static RESET: &str
```



## nu_ansi_term::ansi::Suffix

*Struct*

Like `AnsiString`, but only displays the style suffix.

This type implements the `Display` trait, meaning it can be written to a
`std::fmt` formatting without doing any extra allocation, and written to a
string with the `.to_string()` method. For examples, see
[`Style::suffix`](struct.Style.html#method.suffix).

**Tuple Struct**: `()`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



