**regex_syntax > unicode**

# Module: unicode

## Contents

**Structs**

- [`CaseFoldError`](#casefolderror) - An error that occurs when Unicode-aware simple case folding fails.
- [`UnicodeWordError`](#unicodeworderror) - An error that occurs when the Unicode-aware `\w` class is unavailable.

---

## regex_syntax::unicode::CaseFoldError

*Struct*

An error that occurs when Unicode-aware simple case folding fails.

This error can occur when the case mapping tables necessary for Unicode
aware case folding are unavailable. This only occurs when the
`unicode-case` feature is disabled. (The feature is enabled by default.)

**Tuple Struct**: `()`

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



## regex_syntax::unicode::UnicodeWordError

*Struct*

An error that occurs when the Unicode-aware `\w` class is unavailable.

This error can occur when the data tables necessary for the Unicode aware
Perl character class `\w` are unavailable. This only occurs when the
`unicode-perl` feature is disabled. (The feature is enabled by default.)

**Tuple Struct**: `()`

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



