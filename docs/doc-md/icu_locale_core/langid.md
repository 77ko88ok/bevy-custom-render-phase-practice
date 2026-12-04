**icu_locale_core > langid**

# Module: langid

## Contents

**Structs**

- [`LanguageIdentifier`](#languageidentifier) - A core struct representing a [`Unicode BCP47 Language Identifier`].

---

## icu_locale_core::langid::LanguageIdentifier

*Struct*

A core struct representing a [`Unicode BCP47 Language Identifier`].

# Ordering

This type deliberately does not implement `Ord` or `PartialOrd` because there are
multiple possible orderings. Depending on your use case, two orderings are available:

1. A string ordering, suitable for stable serialization: [`LanguageIdentifier::strict_cmp`]
2. A struct ordering, suitable for use with a `BTreeSet`: [`LanguageIdentifier::total_cmp`]

See issue: <https://github.com/unicode-org/icu4x/issues/1215>

# Parsing

Unicode recognizes three levels of standard conformance for any language identifier:

 * *well-formed* - syntactically correct
 * *valid* - well-formed and only uses registered language, region, script and variant subtags...
 * *canonical* - valid and no deprecated codes or structure.

At the moment parsing normalizes a well-formed language identifier converting
`_` separators to `-` and adjusting casing to conform to the Unicode standard.

Any syntactically invalid subtags will cause the parsing to fail with an error.

This operation normalizes syntax to be well-formed. No legacy subtag replacements is performed.
For validation and canonicalization, see `LocaleCanonicalizer`.

# Serde

This type implements `serde::Serialize` and `serde::Deserialize` if the
`"serde"` Cargo feature is enabled on the crate.

The value will be serialized as a string and parsed when deserialized.
For tips on efficient storage and retrieval of locales, see [`crate::zerovec`].

# Examples

Simple example:

```
use icu::locale::{
    langid,
    subtags::{language, region},
};

let li = langid!("en-US");

assert_eq!(li.language, language!("en"));
assert_eq!(li.script, None);
assert_eq!(li.region, Some(region!("US")));
assert_eq!(li.variants.len(), 0);
```

More complex example:

```
use icu::locale::{
    langid,
    subtags::{language, region, script, variant},
};

let li = langid!("eN-latn-Us-Valencia");

assert_eq!(li.language, language!("en"));
assert_eq!(li.script, Some(script!("Latn")));
assert_eq!(li.region, Some(region!("US")));
assert_eq!(li.variants.first(), Some(&variant!("valencia")));
```

[`Unicode BCP47 Language Identifier`]: https://unicode.org/reports/tr35/tr35.html#Unicode_language_identifier

**Fields:**
- `language: subtags::Language` - Language subtag of the language identifier.
- `script: Option<subtags::Script>` - Script subtag of the language identifier.
- `region: Option<subtags::Region>` - Region subtag of the language identifier.
- `variants: subtags::Variants` - Variant subtags of the language identifier.

**Methods:**

- `fn to_string(self: &Self) -> $crate::_internal::String` - Converts the given value to a `String`.
- `fn try_from_str(s: &str) -> Result<Self, ParseError>` - A constructor which takes a utf8 slice, parses it and
- `fn try_from_utf8(code_units: &[u8]) -> Result<Self, ParseError>` - See [`Self::try_from_str`]
- `fn try_from_locale_bytes(v: &[u8]) -> Result<Self, ParseError>` - A constructor which takes a utf8 slice which may contain extension keys,
- `fn is_unknown(self: &Self) -> bool` - Whether this [`LanguageIdentifier`] equals [`LanguageIdentifier::UNKNOWN`].
- `fn normalize_utf8(input: &[u8]) -> Result<Cow<str>, ParseError>` - Normalize the language identifier (operating on UTF-8 formatted byte slices)
- `fn normalize(input: &str) -> Result<Cow<str>, ParseError>` - Normalize the language identifier (operating on strings)
- `fn strict_cmp(self: &Self, other: &[u8]) -> Ordering` - Compare this [`LanguageIdentifier`] with BCP-47 bytes.
- `fn total_cmp(self: &Self, other: &Self) -> Ordering` - Compare this [`LanguageIdentifier`] with another [`LanguageIdentifier`] field-by-field.
- `fn normalizing_eq(self: &Self, other: &str) -> bool` - Compare this `LanguageIdentifier` with a potentially unnormalized BCP-47 string.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **From**
  - `fn from(language: subtags::Language) -> Self`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **From**
  - `fn from(loc: Locale) -> Self`
- **From**
  - `fn from(lsr: (subtags::Language, Option<subtags::Script>, Option<subtags::Region>)) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(region: Option<subtags::Region>) -> Self`
- **Writeable**
  - `fn write_to<W>(self: &Self, sink: & mut W) -> core::fmt::Result`
  - `fn writeable_length_hint(self: &Self) -> writeable::LengthHint`
  - `fn writeable_borrow(self: &Self) -> Option<&str>`
- **From**
  - `fn from(script: Option<subtags::Script>) -> Self`
- **AsRef**
  - `fn as_ref(self: &Self) -> &LanguageIdentifier`



