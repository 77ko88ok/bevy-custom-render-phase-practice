**icu_locale_core > subtags > region**

# Module: subtags::region

## Contents

**Structs**

- [`Region`](#region) - A region subtag (examples: `"US"`, `"CN"`, `"001"` etc.)

---

## icu_locale_core::subtags::region::Region

*Struct*

A region subtag (examples: `"US"`, `"CN"`, `"001"` etc.)

[`Region`] represents a Unicode region code conformant to the
[`unicode_region_subtag`] field of the Language and Locale Identifier,
i.e. an [ISO 3166-1 alpha 2] or [UN M.49] (macro regions only) value.

# Examples

```
use icu::locale::subtags::Region;

let region: Region =
    "DE".parse().expect("Failed to parse a region subtag.");
```

[`unicode_region_subtag`]: https://unicode.org/reports/tr35/#unicode_region_subtag_validity
[ISO 3166-1 alpha 2]: https://en.wikipedia.org/wiki/ISO_3166-1
[UN M.49]: https://en.wikipedia.org/wiki/UN_M49

**Tuple Struct**: `()`

**Methods:**

- `fn is_alphabetic(self: &Self) -> bool` - Returns true if the Region has an alphabetic code.
- `fn to_string(self: &Self) -> $crate::_internal::String` - Converts the given value to a `String`.
- `fn try_from_str(s: &str) -> Result<Self, crate::parser::errors::ParseError>` - A constructor which takes a str slice, parses it and
- `fn try_from_utf8(code_units: &[u8]) -> Result<Self, crate::parser::errors::ParseError>` - See [`Self::try_from_str`]
- `fn try_from_raw(raw: [u8; 3]) -> Result<Self, crate::parser::errors::ParseError>` - Safely creates a [`Region`] from its raw format
- `fn from_raw_unchecked(v: [u8; 3]) -> Self` - Unsafely creates a [`Region`] from its raw format
- `fn into_raw(self: Self) -> [u8; 3]` - Deconstructs into a raw format to be consumed by
- `fn as_str(self: &Self) -> &str` - A helper function for displaying as a `&str`.
- `fn strict_cmp(self: Self, other: &[u8]) -> core::cmp::Ordering` - Compare with BCP-47 bytes.
- `fn normalizing_eq(self: Self, other: &str) -> bool` - Compare with a potentially unnormalized BCP-47 string.

**Traits:** Copy, NicheBytes, ZeroMapKV, Eq

**Trait Implementations:**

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
- **Writeable**
  - `fn write_to<W>(self: &Self, sink: & mut W) -> core::fmt::Result`
  - `fn write_to_parts<S>(self: &Self, sink: & mut S) -> core::fmt::Result`
  - `fn writeable_length_hint(self: &Self) -> $crate::LengthHint`
  - `fn writeable_borrow(self: &Self) -> Option<&str>`
  - `fn write_to_string(self: &Self) -> $crate::_internal::Cow<str>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



