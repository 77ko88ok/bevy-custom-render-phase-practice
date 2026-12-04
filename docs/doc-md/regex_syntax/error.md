**regex_syntax > error**

# Module: error

## Contents

**Enums**

- [`Error`](#error) - This error type encompasses any error that can be returned by this crate.

---

## regex_syntax::error::Error

*Enum*

This error type encompasses any error that can be returned by this crate.

This error type is marked as `non_exhaustive`. This means that adding a
new variant is not considered a breaking change.

**Variants:**
- `Parse(ast::Error)` - An error that occurred while translating concrete syntax into abstract
- `Translate(hir::Error)` - An error that occurred while translating abstract syntax into a high

**Traits:** Eq, Error

**Trait Implementations:**

- **From**
  - `fn from(err: hir::Error) -> Error`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **From**
  - `fn from(err: ast::Error) -> Error`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



