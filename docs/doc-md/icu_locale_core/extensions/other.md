**icu_locale_core > extensions > other**

# Module: extensions::other

## Contents

**Structs**

- [`Other`](#other) - A list of [`Other Use Extensions`] as defined in [`Unicode Locale

---

## icu_locale_core::extensions::other::Other

*Struct*

A list of [`Other Use Extensions`] as defined in [`Unicode Locale
Identifier`] specification.

Those extensions are treated as a pass-through, and no Unicode related
behavior depends on them.

# Examples

```
use icu::locale::extensions::other::Other;
use icu::locale::subtags::Subtag;

let subtag1: Subtag = "foo".parse().expect("Failed to parse a Subtag.");
let subtag2: Subtag = "bar".parse().expect("Failed to parse a Subtag.");

let other = Other::from_vec_unchecked(b'a', vec![subtag1, subtag2]);
assert_eq!(&other.to_string(), "a-foo-bar");
```

[`Other Use Extensions`]: https://unicode.org/reports/tr35/#other_extensions
[`Unicode Locale Identifier`]: https://unicode.org/reports/tr35/#Unicode_locale_identifier

**Methods:**

- `fn to_string(self: &Self) -> $crate::_internal::String` - Converts the given value to a `String`.
- `fn try_from_str(s: &str) -> Result<Self, ParseError>` - A constructor which takes a str slice, parses it and
- `fn try_from_utf8(code_units: &[u8]) -> Result<Self, ParseError>` - See [`Self::try_from_str`]
- `fn from_vec_unchecked(ext: u8, keys: Vec<Subtag>) -> Self` - A constructor which takes a pre-sorted list of [`Subtag`].
- `fn get_ext_str(self: &Self) -> &str` - Gets the tag character for this extension as a &str.
- `fn get_ext(self: &Self) -> char` - Gets the tag character for this extension as a char.
- `fn get_ext_byte(self: &Self) -> u8` - Gets the tag character for this extension as a byte.

**Traits:** Eq

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Writeable**
  - `fn write_to<W>(self: &Self, sink: & mut W) -> core::fmt::Result`
  - `fn writeable_length_hint(self: &Self) -> writeable::LengthHint`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



