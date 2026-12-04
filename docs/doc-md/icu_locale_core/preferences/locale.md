**icu_locale_core > preferences > locale**

# Module: preferences::locale

## Contents

**Structs**

- [`LocalePreferences`](#localepreferences) - The structure storing locale subtags used in preferences.

---

## icu_locale_core::preferences::locale::LocalePreferences

*Struct*

The structure storing locale subtags used in preferences.

**Methods:**

- `fn to_data_locale_region_priority(self: Self) -> DataLocale` - Convert to a [`DataLocale`], with region-based fallback priority
- `fn to_data_locale_language_priority(self: Self) -> DataLocale` - Convert to a `DataLocale`, with language-based fallback priority
- `fn default() -> Self` - Constructs a new [`LocalePreferences`] struct with the defaults.
- `fn from_locale_strict(loc: &crate::Locale) -> Result<Self, Self>` - Construct a `LocalePreferences` from a `Locale`
- `fn language(self: &Self) -> Language` - Preference of Language
- `fn region(self: &Self) -> Option<Region>` - Preference of Region
- `fn extend(self: & mut Self, other: LocalePreferences)` - Extends the preferences with the values from another set of preferences.

**Traits:** Copy, Eq

**Trait Implementations:**

- **From**
  - `fn from(lid: &crate::LanguageIdentifier) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **From**
  - `fn from(loc: &crate::Locale) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



