**icu_locale_core > extensions > unicode > subdivision**

# Module: extensions::unicode::subdivision

## Contents

**Structs**

- [`SubdivisionId`](#subdivisionid) - A Subivision Id as defined in [`Unicode Locale Identifier`].
- [`SubdivisionSuffix`](#subdivisionsuffix) - A subdivision suffix used in [`SubdivisionId`].

---

## icu_locale_core::extensions::unicode::subdivision::SubdivisionId

*Struct*

A Subivision Id as defined in [`Unicode Locale Identifier`].

Subdivision Id is used in [`Unicode`] extensions:
 * `rg` - Regional Override
 * `sd` - Regional Subdivision

In both cases the subdivision is composed of a [`Region`] and a [`SubdivisionSuffix`] which represents
different meaning depending on the key.

[`Unicode Locale Identifier`]: https://unicode.org/reports/tr35/tr35.html#unicode_subdivision_id
[`Unicode`]: crate::extensions::unicode::Unicode

# Examples

```
use icu::locale::{
    extensions::unicode::{SubdivisionId, subdivision_suffix},
    subtags::region,
};

// "zzzz" means "unknown subdivision"
let ss = subdivision_suffix!("zzzz");
let region = region!("gb");

let si = SubdivisionId::new(region, ss);

assert_eq!(si.to_string(), "gbzzzz");
```

**Fields:**
- `region: crate::subtags::Region` - A region field of a Subdivision Id.
- `suffix: SubdivisionSuffix` - A subdivision suffix field of a Subdivision Id.

**Methods:**

- `fn to_string(self: &Self) -> $crate::_internal::String` - Converts the given value to a `String`.
- `fn new(region: Region, suffix: SubdivisionSuffix) -> Self` - Returns a new [`SubdivisionId`].
- `fn try_from_str(s: &str) -> Result<Self, ParseError>` - A constructor which takes a str slice, parses it and
- `fn try_from_utf8(code_units: &[u8]) -> Result<Self, ParseError>` - See [`Self::try_from_str`]
- `fn into_subtag(self: Self) -> Subtag` - Convert to [`Subtag`]

**Traits:** Copy, Eq

**Trait Implementations:**

- **Writeable**
  - `fn write_to<W>(self: &Self, sink: & mut W) -> core::fmt::Result`
  - `fn writeable_length_hint(self: &Self) -> writeable::LengthHint`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`



## icu_locale_core::extensions::unicode::subdivision::SubdivisionSuffix

*Struct*

A subdivision suffix used in [`SubdivisionId`].

This suffix represents a specific subdivision code under a given [`Region`].
For example the value of [`SubdivisionId`] may be `gbsct`, where the [`SubdivisionSuffix`]
is `sct` for Scotland.

Such a value associated with a key `rg` means that the locale should use Unit Preferences
(default calendar, currency, week data, time cycle, measurement system) for Scotland, even if the
[`LanguageIdentifier`](crate::LanguageIdentifier) is `en-US`.

A subdivision suffix has to be a sequence of alphanumerical characters no
shorter than one and no longer than four characters.


# Examples

```
use icu::locale::extensions::unicode::{
    SubdivisionSuffix, subdivision_suffix,
};

let ss: SubdivisionSuffix =
    "sct".parse().expect("Failed to parse a SubdivisionSuffix.");

assert_eq!(ss, subdivision_suffix!("sct"));
```

**Tuple Struct**: `()`

**Methods:**

- `fn to_string(self: &Self) -> $crate::_internal::String` - Converts the given value to a `String`.
- `fn try_from_str(s: &str) -> Result<Self, crate::parser::errors::ParseError>` - A constructor which takes a str slice, parses it and
- `fn try_from_utf8(code_units: &[u8]) -> Result<Self, crate::parser::errors::ParseError>` - See [`Self::try_from_str`]
- `fn try_from_raw(raw: [u8; 4]) -> Result<Self, crate::parser::errors::ParseError>` - Safely creates a [`SubdivisionSuffix`] from its raw format
- `fn from_raw_unchecked(v: [u8; 4]) -> Self` - Unsafely creates a [`SubdivisionSuffix`] from its raw format
- `fn into_raw(self: Self) -> [u8; 4]` - Deconstructs into a raw format to be consumed by
- `fn as_str(self: &Self) -> &str` - A helper function for displaying as a `&str`.
- `fn strict_cmp(self: Self, other: &[u8]) -> core::cmp::Ordering` - Compare with BCP-47 bytes.
- `fn normalizing_eq(self: Self, other: &str) -> bool` - Compare with a potentially unnormalized BCP-47 string.

**Traits:** NicheBytes, ZeroMapKV, Eq, Copy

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



