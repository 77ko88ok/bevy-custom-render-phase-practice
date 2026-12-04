**icu_locale_core > extensions > unicode > attributes**

# Module: extensions::unicode::attributes

## Contents

**Structs**

- [`Attributes`](#attributes) - A set of [`Attribute`] elements as defined in [`Unicode Extension Attributes`].

---

## icu_locale_core::extensions::unicode::attributes::Attributes

*Struct*

A set of [`Attribute`] elements as defined in [`Unicode Extension Attributes`].

[`Unicode Extension Attributes`]: https://unicode.org/reports/tr35/tr35.html#u_Extension

# Examples

```
use icu::locale::extensions::unicode::{Attribute, Attributes};

let attribute1: Attribute =
    "foobar".parse().expect("Failed to parse a variant subtag.");

let attribute2: Attribute = "testing"
    .parse()
    .expect("Failed to parse a variant subtag.");
let mut v = vec![attribute1, attribute2];
v.sort();
v.dedup();

let attributes: Attributes = Attributes::from_vec_unchecked(v);
assert_eq!(attributes.to_string(), "foobar-testing");
```

**Tuple Struct**: `()`

**Methods:**

- `fn to_string(self: &Self) -> $crate::_internal::String` - Converts the given value to a `String`.
- `fn new() -> Self` - Returns a new empty set of attributes. Same as [`default()`](Default::default()), but is `const`.
- `fn try_from_str(s: &str) -> Result<Self, ParseError>` - A constructor which takes a str slice, parses it and
- `fn try_from_utf8(code_units: &[u8]) -> Result<Self, ParseError>` - See [`Self::try_from_str`]
- `fn from_vec_unchecked(input: Vec<Attribute>) -> Self` - A constructor which takes a pre-sorted list of [`Attribute`] elements.
- `fn clear(self: & mut Self) -> Self` - Empties the [`Attributes`] list.
- `fn extend_from_attributes(self: & mut Self, other: Attributes)` - Extends the `Attributes` with values from another `Attributes`.

**Traits:** Eq

**Trait Implementations:**

- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Deref**
  - `fn deref(self: &Self) -> &[Attribute]`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Writeable**
  - `fn write_to<W>(self: &Self, sink: & mut W) -> core::fmt::Result`
  - `fn writeable_length_hint(self: &Self) -> writeable::LengthHint`
  - `fn writeable_borrow(self: &Self) -> Option<&str>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



