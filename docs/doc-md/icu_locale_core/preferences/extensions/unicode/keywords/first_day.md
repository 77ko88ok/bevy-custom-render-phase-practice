**icu_locale_core > preferences > extensions > unicode > keywords > first_day**

# Module: preferences::extensions::unicode::keywords::first_day

## Contents

**Enums**

- [`FirstDay`](#firstday) - A Unicode First Day Identifier defines the preferred first day of the week for calendar display.

---

## icu_locale_core::preferences::extensions::unicode::keywords::first_day::FirstDay

*Enum*

A Unicode First Day Identifier defines the preferred first day of the week for calendar display.

Specifying "fw" in a locale identifier overrides the default value specified by
supplemental week data for the region.

The valid values are listed in [LDML](https://unicode.org/reports/tr35/#UnicodeFirstDayIdentifier).

**Variants:**
- `Sun` - Sunday
- `Mon` - Monday
- `Tue` - Tuesday
- `Wed` - Wednesday
- `Thu` - Thursday
- `Fri` - Friday
- `Sat` - Saturday

**Methods:**

- `fn as_str(self: &Self) -> &'static str` - A helper function for displaying as a `&str`.

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **TryFrom**
  - `fn try_from(value: &$crate::extensions::unicode::Value) -> Result<Self, <Self as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PreferenceKey**
  - `fn unicode_extension_key() -> Option<$crate::extensions::unicode::Key>`
  - `fn try_from_key_value(key: &$crate::extensions::unicode::Key, value: &$crate::extensions::unicode::Value) -> Result<Option<Self>, $crate::preferences::extensions::unicode::errors::PreferencesParseError>`
  - `fn unicode_extension_value(self: &Self) -> Option<$crate::extensions::unicode::Value>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



