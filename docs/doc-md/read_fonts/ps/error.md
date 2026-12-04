**read_fonts > ps > error**

# Module: ps::error

## Contents

**Enums**

- [`Error`](#error) - Errors that are specific to PostScript processing.

---

## read_fonts::ps::error::Error

*Enum*

Errors that are specific to PostScript processing.

**Variants:**
- `InvalidFontFormat`
- `InvalidIndexOffsetSize(u8)`
- `ZeroOffsetInIndex`
- `InvalidVariationStoreIndex(u16)`
- `StackOverflow`
- `StackUnderflow`
- `InvalidStackAccess(usize)`
- `ExpectedI32StackEntry(usize)`
- `InvalidNumber`
- `InvalidDictOperator(u8)`
- `InvalidCharstringOperator(u8)`
- `CharstringNestingDepthLimitExceeded`
- `MissingSubroutines`
- `MissingBlendState`
- `MissingFdArray`
- `MissingPrivateDict`
- `MissingCharstrings`
- `MissingCharset`
- `InvalidSeacCode(i32)`
- `Read(crate::ReadError)`

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> Option<&dyn core::error::Error>`
- **From**
  - `fn from(value: ReadError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



