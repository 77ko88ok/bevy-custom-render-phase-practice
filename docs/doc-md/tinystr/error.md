**tinystr > error**

# Module: error

## Contents

**Enums**

- [`ParseError`](#parseerror)

---

## tinystr::error::ParseError

*Enum*

**Variants:**
- `TooLong{ max: usize, len: usize }`
- `ContainsNull`
- `NonAscii`

**Traits:** Error, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



