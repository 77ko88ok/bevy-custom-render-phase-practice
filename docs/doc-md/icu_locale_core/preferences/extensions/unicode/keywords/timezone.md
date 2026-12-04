**icu_locale_core > preferences > extensions > unicode > keywords > timezone**

# Module: preferences::extensions::unicode::keywords::timezone

## Contents

**Structs**

- [`TimeZoneShortId`](#timezoneshortid) - A Unicode Timezone Identifier defines a timezone.

---

## icu_locale_core::preferences::extensions::unicode::keywords::timezone::TimeZoneShortId

*Struct*

A Unicode Timezone Identifier defines a timezone.

The valid values are listed in [LDML](https://unicode.org/reports/tr35/#UnicodeTimezoneIdentifier).

**Tuple Struct**: `()`

**Traits:** Eq, Copy

**Trait Implementations:**

- **PreferenceKey**
  - `fn unicode_extension_key() -> Option<$crate::extensions::unicode::Key>`
  - `fn try_from_key_value(key: &$crate::extensions::unicode::Key, value: &$crate::extensions::unicode::Value) -> Result<Option<Self>, $crate::preferences::extensions::unicode::errors::PreferencesParseError>`
  - `fn unicode_extension_value(self: &Self) -> Option<$crate::extensions::unicode::Value>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **TryFrom**
  - `fn try_from(input: $crate::extensions::unicode::Value) -> Result<Self, <Self as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **TryFrom**
  - `fn try_from(input: &$crate::extensions::unicode::Value) -> Result<Self, <Self as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



