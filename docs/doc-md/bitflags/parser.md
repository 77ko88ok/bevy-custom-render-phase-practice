**bitflags > parser**

# Module: parser

## Contents

**Structs**

- [`ParseError`](#parseerror) - An error encountered while parsing flags from text.

**Functions**

- [`from_str`](#from_str) - Parse a flags value from text.
- [`from_str_strict`](#from_str_strict) - Parse a flags value from text.
- [`from_str_truncate`](#from_str_truncate) - Parse a flags value from text.
- [`to_writer`](#to_writer) - Write a flags value as text.
- [`to_writer_strict`](#to_writer_strict) - Write only the contained, defined, named flags in a flags value as text.
- [`to_writer_truncate`](#to_writer_truncate) - Write a flags value as text, ignoring any unknown bits.

**Traits**

- [`ParseHex`](#parsehex) - Parse a value from a hex string.
- [`WriteHex`](#writehex) - Encode a value as a hex string.

---

## bitflags::parser::ParseError

*Struct*

An error encountered while parsing flags from text.

**Tuple Struct**: `()`

**Methods:**

- `fn invalid_hex_flag<impl fmt::Display>(flag: impl Trait) -> Self` - An invalid hex flag was encountered.
- `fn invalid_named_flag<impl fmt::Display>(flag: impl Trait) -> Self` - A named flag that doesn't correspond to any on the flags type was encountered.
- `fn empty_flag() -> Self` - A hex or named flag wasn't found between separators.

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bitflags::parser::ParseHex

*Trait*

Parse a value from a hex string.

**Methods:**

- `parse_hex`: Parse the value from hex.



## bitflags::parser::WriteHex

*Trait*

Encode a value as a hex string.

Implementors of this trait should not write the `0x` prefix.

**Methods:**

- `write_hex`: Write the value as hex.



## bitflags::parser::from_str

*Function*

Parse a flags value from text.

This function will fail on any names that don't correspond to defined flags.
Unknown bits will be retained.

```rust
fn from_str<B>(input: &str) -> Result<B, ParseError>
```



## bitflags::parser::from_str_strict

*Function*

Parse a flags value from text.

This function will fail on any names that don't correspond to defined flags.
This function will fail to parse hex values.

```rust
fn from_str_strict<B>(input: &str) -> Result<B, ParseError>
```



## bitflags::parser::from_str_truncate

*Function*

Parse a flags value from text.

This function will fail on any names that don't correspond to defined flags.
Unknown bits will be ignored.

```rust
fn from_str_truncate<B>(input: &str) -> Result<B, ParseError>
```



## bitflags::parser::to_writer

*Function*

Write a flags value as text.

Any bits that aren't part of a contained flag will be formatted as a hex number.

```rust
fn to_writer<B, impl Write>(flags: &B, writer: impl Trait) -> Result<(), fmt::Error>
```



## bitflags::parser::to_writer_strict

*Function*

Write only the contained, defined, named flags in a flags value as text.

```rust
fn to_writer_strict<B, impl Write>(flags: &B, writer: impl Trait) -> Result<(), fmt::Error>
```



## bitflags::parser::to_writer_truncate

*Function*

Write a flags value as text, ignoring any unknown bits.

```rust
fn to_writer_truncate<B, impl Write>(flags: &B, writer: impl Trait) -> Result<(), fmt::Error>
```



