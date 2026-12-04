**icu_locale_core > data**

# Module: data

## Contents

**Structs**

- [`DataLocale`](#datalocale) - A locale type optimized for use in fallbacking and the ICU4X data pipeline.

---

## icu_locale_core::data::DataLocale

*Struct*

A locale type optimized for use in fallbacking and the ICU4X data pipeline.

[`DataLocale`] contains less functionality than [`Locale`] but more than
[`LanguageIdentifier`] for better size and performance while still meeting
the needs of the ICU4X data pipeline.

In general, you should not need to construct one of these directly. If you do,
even though there is a direct `From<Locale>` conversion, you should
convert through the [`LocalePreferences`] type:

```
use icu_locale_core::locale;
use icu_locale_core::preferences::LocalePreferences;
use icu_provider::DataLocale;
use writeable::assert_writeable_eq;

// Locale: American English with British user preferences
let locale = locale!("en-US-u-rg-gbzzzz");

// For language-priority fallback, the region override is ignored
let data_locale =
    LocalePreferences::from(&locale).to_data_locale_language_priority();
assert_writeable_eq!(data_locale, "en-US");

// The direct conversion implicitly uses language-priority fallback
// (which is incorrect for some use cases).
assert_eq!(data_locale, DataLocale::from(&locale));

// For region-priority fallback, the region override is applied
let data_locale =
    LocalePreferences::from(&locale).to_data_locale_region_priority();
assert_writeable_eq!(data_locale, "en-GB");
```

[`DataLocale`] only supports `-u-sd` keywords, to reflect the current state of CLDR data
lookup and fallback. This may change in the future.

```
use icu_locale_core::{Locale, locale};
use icu_provider::DataLocale;

let locale = "hi-IN-t-en-h0-hybrid-u-attr-ca-buddhist-sd-inas"
    .parse::<Locale>()
    .unwrap();

assert_eq!(
    DataLocale::from(locale),
    DataLocale::from(locale!("hi-IN-u-sd-inas"))
);
```

[`LocalePreferences`]: crate::preferences::LocalePreferences

**Fields:**
- `language: crate::subtags::Language` - Language subtag
- `script: Option<crate::subtags::Script>` - Script subtag
- `region: Option<crate::subtags::Region>` - Region subtag
- `variant: Option<crate::subtags::Variant>` - Variant subtag
- `subdivision: Option<crate::subtags::Subtag>` - Subivision (-u-sd-) subtag

**Methods:**

- `fn default() -> Self` - `const` version of `Default::default`
- `fn to_string(self: &Self) -> $crate::_internal::String` - Converts the given value to a `String`.
- `fn try_from_str(s: &str) -> Result<Self, ParseError>` - Parses a [`DataLocale`].
- `fn try_from_utf8(code_units: &[u8]) -> Result<Self, ParseError>` - Parses a [`DataLocale`] from a UTF-8 byte slice.
- `fn total_cmp(self: &Self, other: &Self) -> Ordering` - Returns an ordering suitable for use in [`BTreeSet`].
- `fn strict_cmp(self: &Self, other: &[u8]) -> Ordering` - Compare this [`DataLocale`] with BCP-47 bytes.
- `fn is_unknown(self: &Self) -> bool` - Returns whether this [`DataLocale`] is `und` in the locale and extensions portion.
- `fn into_locale(self: Self) -> Locale` - Converts this `DataLocale` into a [`Locale`].

**Traits:** Eq, Copy

**Trait Implementations:**

- **Writeable**
  - `fn write_to<W>(self: &Self, sink: & mut W) -> core::fmt::Result`
  - `fn writeable_length_hint(self: &Self) -> writeable::LengthHint`
  - `fn writeable_borrow(self: &Self) -> Option<&str>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from((l, s, r): (Language, Option<Script>, Option<Region>)) -> Self`
- **From**
  - `fn from(langid: LanguageIdentifier) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **From**
  - `fn from(locale: &Locale) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **From**
  - `fn from(langid: &LanguageIdentifier) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **Default**
  - `fn default() -> Self`
- **From**
  - `fn from(locale: Locale) -> Self`



