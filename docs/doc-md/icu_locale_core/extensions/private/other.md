**icu_locale_core > extensions > private > other**

# Module: extensions::private::other

## Contents

**Structs**

- [`Subtag`](#subtag) - A single item used in a list of [`Private`](super::Private) extensions.

---

## icu_locale_core::extensions::private::other::Subtag

*Struct*

A single item used in a list of [`Private`](super::Private) extensions.

The subtag has to be an ASCII alphanumerical string no shorter than
one character and no longer than eight.

# Examples

```
use icu::locale::extensions::private::Subtag;

let subtag1: Subtag = "Foo".parse().expect("Failed to parse a Subtag.");

assert_eq!(subtag1.as_str(), "foo");
```

Notice: This is different from the generic [`Subtag`](crate::subtags::Subtag)
which is between two and eight characters.

```
use icu::locale::extensions::private;
use icu::locale::subtags;

let subtag: Result<private::Subtag, _> = "f".parse();
assert!(subtag.is_ok());

let subtag: Result<subtags::Subtag, _> = "f".parse();
assert!(subtag.is_err());
```

**Tuple Struct**: `()`

**Methods:**

- `fn to_string(self: &Self) -> $crate::_internal::String` - Converts the given value to a `String`.
- `fn try_from_str(s: &str) -> Result<Self, crate::parser::errors::ParseError>` - A constructor which takes a str slice, parses it and
- `fn try_from_utf8(code_units: &[u8]) -> Result<Self, crate::parser::errors::ParseError>` - See [`Self::try_from_str`]
- `fn try_from_raw(raw: [u8; 8]) -> Result<Self, crate::parser::errors::ParseError>` - Safely creates a [`Subtag`] from its raw format
- `fn from_raw_unchecked(v: [u8; 8]) -> Self` - Unsafely creates a [`Subtag`] from its raw format
- `fn into_raw(self: Self) -> [u8; 8]` - Deconstructs into a raw format to be consumed by
- `fn as_str(self: &Self) -> &str` - A helper function for displaying as a `&str`.
- `fn strict_cmp(self: Self, other: &[u8]) -> core::cmp::Ordering` - Compare with BCP-47 bytes.
- `fn normalizing_eq(self: Self, other: &str) -> bool` - Compare with a potentially unnormalized BCP-47 string.

**Traits:** Copy, ZeroMapKV, NicheBytes, Eq

**Trait Implementations:**

- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **ULE**
  - `fn validate_bytes(bytes: &[u8]) -> Result<(), zerovec::ule::UleError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Writeable**
  - `fn write_to<W>(self: &Self, sink: & mut W) -> core::fmt::Result`
  - `fn write_to_parts<S>(self: &Self, sink: & mut S) -> core::fmt::Result`
  - `fn writeable_length_hint(self: &Self) -> $crate::LengthHint`
  - `fn writeable_borrow(self: &Self) -> Option<&str>`
  - `fn write_to_string(self: &Self) -> $crate::_internal::Cow<str>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **AsULE**
  - `fn to_unaligned(self: Self) -> <Self as >::ULE`
  - `fn from_unaligned(unaligned: <Self as >::ULE) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



