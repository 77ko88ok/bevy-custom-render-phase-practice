**icu_locale_core > extensions > unicode**

# Module: extensions::unicode

## Contents

**Structs**

- [`Unicode`](#unicode) - Unicode Extensions provide information about user preferences in a given locale.

---

## icu_locale_core::extensions::unicode::Unicode

*Struct*

Unicode Extensions provide information about user preferences in a given locale.

A list of [`Unicode BCP47 U Extensions`] as defined in [`Unicode Locale
Identifier`] specification.

Unicode extensions provide subtags that specify language and/or locale-based behavior
or refinements to language tags, according to work done by the Unicode Consortium.
(See [`RFC 6067`] for details).

[`Unicode BCP47 U Extensions`]: https://unicode.org/reports/tr35/#u_Extension
[`RFC 6067`]: https://www.ietf.org/rfc/rfc6067.txt
[`Unicode Locale Identifier`]: https://unicode.org/reports/tr35/#Unicode_locale_identifier

# Examples

```
use icu::locale::Locale;
use icu::locale::extensions::unicode::{key, value};

let loc: Locale =
    "de-u-hc-h12-ca-buddhist".parse().expect("Parsing failed.");

assert_eq!(
    loc.extensions.unicode.keywords.get(&key!("ca")),
    Some(&value!("buddhist"))
);
```

**Fields:**
- `keywords: Keywords` - The key-value pairs present in this locale extension, with each extension key subtag
- `attributes: Attributes` - A canonically ordered sequence of single standalone subtags for this locale extension.

**Methods:**

- `fn to_string(self: &Self) -> $crate::_internal::String` - Converts the given value to a `String`.
- `fn new() -> Self` - Returns a new empty map of Unicode extensions. Same as [`default()`](Default::default()), but is `const`.
- `fn try_from_str(s: &str) -> Result<Self, ParseError>` - A constructor which takes a str slice, parses it and
- `fn try_from_utf8(code_units: &[u8]) -> Result<Self, ParseError>` - See [`Self::try_from_str`]
- `fn is_empty(self: &Self) -> bool` - Returns [`true`] if there list of keywords and attributes is empty.
- `fn clear(self: & mut Self)` - Clears all Unicode extension keywords and attributes, effectively removing
- `fn total_cmp(self: &Self, other: &Self) -> Ordering` - Returns an ordering suitable for use in [`BTreeSet`].
- `fn extend(self: & mut Self, other: Unicode)` - Extends the `Unicode` with values from  another `Unicode`.

**Traits:** Eq

**Trait Implementations:**

- **Writeable**
  - `fn write_to<W>(self: &Self, sink: & mut W) -> core::fmt::Result`
  - `fn writeable_length_hint(self: &Self) -> writeable::LengthHint`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



