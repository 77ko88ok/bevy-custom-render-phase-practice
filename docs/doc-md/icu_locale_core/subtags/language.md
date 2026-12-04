**icu_locale_core > subtags > language**

# Module: subtags::language

## Contents

**Structs**

- [`Language`](#language) - A language subtag (examples: `"en"`, `"csb"`, `"zh"`, `"und"`, etc.)

---

## icu_locale_core::subtags::language::Language

*Struct*

A language subtag (examples: `"en"`, `"csb"`, `"zh"`, `"und"`, etc.)

[`Language`] represents a Unicode base language code conformant to the
[`unicode_language_subtag`] field of the Language and Locale Identifier,
i.e. an [ISO 639] value.

# Examples

```
use icu::locale::subtags::Language;

let language: Language =
    "en".parse().expect("Failed to parse a language subtag.");
```

If the [`Language`] has no value assigned, it serializes to a string `"und"`, which
can be then parsed back to an empty [`Language`] field.

# Examples

```
use icu::locale::subtags::Language;

assert_eq!(Language::UNKNOWN.as_str(), "und");
```

`Notice`: ICU4X uses a narrow form of language subtag of 2-3 characters.
The specification allows language subtag to optionally also be 5-8 characters
but that form has not been used and ICU4X does not support it right now.

[`unicode_language_subtag`]: https://unicode.org/reports/tr35/#unicode_language_subtag_validity
[ISO 639]: https://en.wikipedia.org/wiki/ISO_639

**Tuple Struct**: `()`

**Methods:**

- `fn to_string(self: &Self) -> $crate::_internal::String` - Converts the given value to a `String`.
- `fn is_unknown(self: Self) -> bool` - Whether this [`Language`] equals [`Language::UNKNOWN`].
- `fn try_from_str(s: &str) -> Result<Self, crate::parser::errors::ParseError>` - A constructor which takes a str slice, parses it and
- `fn try_from_utf8(code_units: &[u8]) -> Result<Self, crate::parser::errors::ParseError>` - See [`Self::try_from_str`]
- `fn try_from_raw(raw: [u8; 3]) -> Result<Self, crate::parser::errors::ParseError>` - Safely creates a [`Language`] from its raw format
- `fn from_raw_unchecked(v: [u8; 3]) -> Self` - Unsafely creates a [`Language`] from its raw format
- `fn into_raw(self: Self) -> [u8; 3]` - Deconstructs into a raw format to be consumed by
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



