**icu_locale_core > subtags > variant**

# Module: subtags::variant

## Contents

**Structs**

- [`Variant`](#variant) - A variant subtag (examples: `"macos"`, `"posix"`, `"1996"` etc.)

---

## icu_locale_core::subtags::variant::Variant

*Struct*

A variant subtag (examples: `"macos"`, `"posix"`, `"1996"` etc.)

[`Variant`] represents a Unicode base language code conformant to the
[`unicode_variant_subtag`] field of the Language and Locale Identifier.

# Examples

```
use icu::locale::subtags::Variant;

let variant: Variant =
    "macos".parse().expect("Failed to parse a variant subtag.");
```

[`unicode_variant_subtag`]: https://unicode.org/reports/tr35/#unicode_variant_subtag_validity

**Tuple Struct**: `()`

**Methods:**

- `fn to_string(self: &Self) -> $crate::_internal::String` - Converts the given value to a `String`.
- `fn try_from_str(s: &str) -> Result<Self, crate::parser::errors::ParseError>` - A constructor which takes a str slice, parses it and
- `fn try_from_utf8(code_units: &[u8]) -> Result<Self, crate::parser::errors::ParseError>` - See [`Self::try_from_str`]
- `fn try_from_raw(raw: [u8; 8]) -> Result<Self, crate::parser::errors::ParseError>` - Safely creates a [`Variant`] from its raw format
- `fn from_raw_unchecked(v: [u8; 8]) -> Self` - Unsafely creates a [`Variant`] from its raw format
- `fn into_raw(self: Self) -> [u8; 8]` - Deconstructs into a raw format to be consumed by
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



