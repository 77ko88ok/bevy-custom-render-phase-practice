**icu_locale_core > locale**

# Module: locale

## Contents

**Structs**

- [`Locale`](#locale) - A core struct representing a [`Unicode Locale Identifier`].

---

## icu_locale_core::locale::Locale

*Struct*

A core struct representing a [`Unicode Locale Identifier`].

A locale is made of two parts:
 * Unicode Language Identifier
 * A set of Unicode Extensions

[`Locale`] exposes all of the same fields and methods as [`LanguageIdentifier`], and
on top of that is able to parse, manipulate and serialize unicode extension fields.

# Ordering

This type deliberately does not implement `Ord` or `PartialOrd` because there are
multiple possible orderings. Depending on your use case, two orderings are available:

1. A string ordering, suitable for stable serialization: [`Locale::strict_cmp`]
2. A struct ordering, suitable for use with a `BTreeSet`: [`Locale::total_cmp`]

See issue: <https://github.com/unicode-org/icu4x/issues/1215>

# Parsing

Unicode recognizes three levels of standard conformance for a locale:

 * *well-formed* - syntactically correct
 * *valid* - well-formed and only uses registered language subtags, extensions, keywords, types...
 * *canonical* - valid and no deprecated codes or structure.

Any syntactically invalid subtags will cause the parsing to fail with an error.

This operation normalizes syntax to be well-formed. No legacy subtag replacements is performed.
For validation and canonicalization, see `LocaleCanonicalizer`.

ICU4X's Locale parsing does not allow for non-BCP-47-compatible locales [allowed by UTS 35 for backwards compatability][tr35-bcp].
Furthermore, it currently does not allow for language tags to have more than three characters.

# Serde

This type implements `serde::Serialize` and `serde::Deserialize` if the
`"serde"` Cargo feature is enabled on the crate.

The value will be serialized as a string and parsed when deserialized.
For tips on efficient storage and retrieval of locales, see [`crate::zerovec`].

# Examples

Simple example:

```
use icu::locale::{
    extensions::unicode::{key, value},
    locale,
    subtags::{language, region},
};

let loc = locale!("en-US-u-ca-buddhist");

assert_eq!(loc.id.language, language!("en"));
assert_eq!(loc.id.script, None);
assert_eq!(loc.id.region, Some(region!("US")));
assert_eq!(loc.id.variants.len(), 0);
assert_eq!(
    loc.extensions.unicode.keywords.get(&key!("ca")),
    Some(&value!("buddhist"))
);
```

More complex example:

```
use icu::locale::{Locale, subtags::*};

let loc: Locale = "eN-latn-Us-Valencia-u-hC-H12"
    .parse()
    .expect("Failed to parse.");

assert_eq!(loc.id.language, "en".parse::<Language>().unwrap());
assert_eq!(loc.id.script, "Latn".parse::<Script>().ok());
assert_eq!(loc.id.region, "US".parse::<Region>().ok());
assert_eq!(
    loc.id.variants.first(),
    "valencia".parse::<Variant>().ok().as_ref()
);
```

[`Unicode Locale Identifier`]: https://unicode.org/reports/tr35/tr35.html#Unicode_locale_identifier
[tr35-bcp]: https://unicode.org/reports/tr35/#BCP_47_Conformance

**Fields:**
- `id: crate::LanguageIdentifier` - The basic language/script/region components in the locale identifier along with any variants.
- `extensions: extensions::Extensions` - Any extensions present in the locale identifier.

**Methods:**

- `fn to_string(self: &Self) -> $crate::_internal::String` - Converts the given value to a `String`.
- `fn try_from_str(s: &str) -> Result<Self, ParseError>` - A constructor which takes a utf8 slice, parses it and
- `fn try_from_utf8(code_units: &[u8]) -> Result<Self, ParseError>` - See [`Self::try_from_str`]
- `fn normalize_utf8(input: &[u8]) -> Result<Cow<str>, ParseError>` - Normalize the locale (operating on UTF-8 formatted byte slices)
- `fn normalize(input: &str) -> Result<Cow<str>, ParseError>` - Normalize the locale (operating on strings)
- `fn strict_cmp(self: &Self, other: &[u8]) -> Ordering` - Compare this [`Locale`] with BCP-47 bytes.
- `fn total_cmp(self: &Self, other: &Self) -> Ordering` - Returns an ordering suitable for use in [`BTreeSet`].
- `fn normalizing_eq(self: &Self, other: &str) -> bool` - Compare this `Locale` with a potentially unnormalized BCP-47 string.

**Traits:** Eq

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(region: Option<subtags::Region>) -> Self`
- **Writeable**
  - `fn write_to<W>(self: &Self, sink: & mut W) -> core::fmt::Result`
  - `fn writeable_length_hint(self: &Self) -> writeable::LengthHint`
  - `fn writeable_borrow(self: &Self) -> Option<&str>`
- **From**
  - `fn from(prefs: LocalePreferences) -> Self`
- **From**
  - `fn from(script: Option<subtags::Script>) -> Self`
- **From**
  - `fn from(id: LanguageIdentifier) -> Self`
- **From**
  - `fn from(language: subtags::Language) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **AsRef**
  - `fn as_ref(self: &Self) -> &LanguageIdentifier`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **From**
  - `fn from(lsr: (subtags::Language, Option<subtags::Script>, Option<subtags::Region>)) -> Self`



