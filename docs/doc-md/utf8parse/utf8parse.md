**utf8parse**

# Module: utf8parse

## Contents

**Structs**

- [`Parser`](#parser) - A parser for Utf8 Characters

**Traits**

- [`Receiver`](#receiver) - Handles codepoint and invalid sequence events from the parser.

---

## utf8parse::Parser

*Struct*

A parser for Utf8 Characters

Repeatedly call `advance` with bytes to emit Utf8 characters

**Methods:**

- `fn new() -> Parser` - Create a new Parser
- `fn advance<R>(self: & mut Self, receiver: & mut R, byte: u8)` - Advance the parser

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## utf8parse::Receiver

*Trait*

Handles codepoint and invalid sequence events from the parser.

**Methods:**

- `codepoint`: Called whenever a codepoint is parsed successfully
- `invalid_sequence`: Called when an invalid_sequence is detected



