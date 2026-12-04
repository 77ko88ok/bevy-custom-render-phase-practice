**icu_locale_core > extensions > transform**

# Module: extensions::transform

## Contents

**Structs**

- [`Transform`](#transform) - A list of [`Unicode BCP47 T Extensions`] as defined in [`Unicode Locale

---

## icu_locale_core::extensions::transform::Transform

*Struct*

A list of [`Unicode BCP47 T Extensions`] as defined in [`Unicode Locale
Identifier`] specification.

Transform extension carries information about source language or script of
transformed content, including content that has been transliterated, transcribed,
or translated, or in some other way influenced by the source (See [`RFC 6497`] for details).

# Examples

```
use icu::locale::extensions::transform::{Key, Value};
use icu::locale::{LanguageIdentifier, Locale};

let mut loc: Locale =
    "de-t-en-us-h0-hybrid".parse().expect("Parsing failed.");

let en_us: LanguageIdentifier = "en-US".parse().expect("Parsing failed.");

assert_eq!(loc.extensions.transform.lang, Some(en_us));
let key: Key = "h0".parse().expect("Parsing key failed.");
let value: Value = "hybrid".parse().expect("Parsing value failed.");
assert_eq!(loc.extensions.transform.fields.get(&key), Some(&value));
```
[`Unicode BCP47 T Extensions`]: https://unicode.org/reports/tr35/#t_Extension
[`RFC 6497`]: https://www.ietf.org/rfc/rfc6497.txt
[`Unicode Locale Identifier`]: https://unicode.org/reports/tr35/#Unicode_locale_identifier

**Fields:**
- `lang: Option<crate::LanguageIdentifier>` - The [`LanguageIdentifier`] specified with this locale extension, or `None` if not present.
- `fields: Fields` - The key-value pairs present in this locale extension, with each extension key subtag

**Methods:**

- `fn to_string(self: &Self) -> $crate::_internal::String` - Converts the given value to a `String`.
- `fn new() -> Self` - Returns a new empty map of Transform extensions. Same as [`default()`](Default::default()), but is `const`.
- `fn try_from_str(s: &str) -> Result<Self, ParseError>` - A constructor which takes a str slice, parses it and
- `fn try_from_utf8(code_units: &[u8]) -> Result<Self, ParseError>` - See [`Self::try_from_str`]
- `fn is_empty(self: &Self) -> bool` - Returns `true` if there are no tfields and no tlang in the `TransformExtensionList`.
- `fn clear(self: & mut Self)` - Clears the transform extension, effectively removing it from the locale.
- `fn total_cmp(self: &Self, other: &Self) -> Ordering` - Returns an ordering suitable for use in [`BTreeSet`].

**Traits:** Eq

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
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



