**icu_locale_core > subtags > script**

# Module: subtags::script

## Contents

**Structs**

- [`Script`](#script) - A script subtag (examples: `"Latn"`, `"Arab"`, etc.)

---

## icu_locale_core::subtags::script::Script

*Struct*

A script subtag (examples: `"Latn"`, `"Arab"`, etc.)

[`Script`] represents a Unicode script code conformant to the
[`unicode_script_subtag`] field of the Language and Locale Identifier,
i.e. an [ISO 15924] value.

# Examples

```
use icu::locale::subtags::Script;

let script: Script =
    "Latn".parse().expect("Failed to parse a script subtag.");
```

[`unicode_script_subtag`]: https://unicode.org/reports/tr35/#unicode_script_subtag_validity
[ISO 15924]: https://www.unicode.org/iso15924/index.html

**Tuple Struct**: `()`

**Methods:**

- `fn to_string(self: &Self) -> $crate::_internal::String` - Converts the given value to a `String`.
- `fn try_from_str(s: &str) -> Result<Self, crate::parser::errors::ParseError>` - A constructor which takes a str slice, parses it and
- `fn try_from_utf8(code_units: &[u8]) -> Result<Self, crate::parser::errors::ParseError>` - See [`Self::try_from_str`]
- `fn try_from_raw(raw: [u8; 4]) -> Result<Self, crate::parser::errors::ParseError>` - Safely creates a [`Script`] from its raw format
- `fn from_raw_unchecked(v: [u8; 4]) -> Self` - Unsafely creates a [`Script`] from its raw format
- `fn into_raw(self: Self) -> [u8; 4]` - Deconstructs into a raw format to be consumed by
- `fn as_str(self: &Self) -> &str` - A helper function for displaying as a `&str`.
- `fn strict_cmp(self: Self, other: &[u8]) -> core::cmp::Ordering` - Compare with BCP-47 bytes.
- `fn normalizing_eq(self: Self, other: &str) -> bool` - Compare with a potentially unnormalized BCP-47 string.

**Traits:** Copy, NicheBytes, ZeroMapKV, Eq

**Trait Implementations:**

- **Writeable**
  - `fn write_to<W>(self: &Self, sink: & mut W) -> core::fmt::Result`
  - `fn write_to_parts<S>(self: &Self, sink: & mut S) -> core::fmt::Result`
  - `fn writeable_length_hint(self: &Self) -> $crate::LengthHint`
  - `fn writeable_borrow(self: &Self) -> Option<&str>`
  - `fn write_to_string(self: &Self) -> $crate::_internal::Cow<str>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **ULE**
  - `fn validate_bytes(bytes: &[u8]) -> Result<(), zerovec::ule::UleError>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **AsULE**
  - `fn to_unaligned(self: Self) -> <Self as >::ULE`
  - `fn from_unaligned(unaligned: <Self as >::ULE) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



