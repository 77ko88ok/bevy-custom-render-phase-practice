**icu_locale_core > preferences > extensions > unicode > keywords > hour_cycle**

# Module: preferences::extensions::unicode::keywords::hour_cycle

## Contents

**Enums**

- [`HourCycle`](#hourcycle) - A Unicode Hour Cycle Identifier defines the preferred time cycle. Specifying "hc" in a locale identifier overrides the default value specified by supplemental time data for the region.

---

## icu_locale_core::preferences::extensions::unicode::keywords::hour_cycle::HourCycle

*Enum*

A Unicode Hour Cycle Identifier defines the preferred time cycle. Specifying "hc" in a locale identifier overrides the default value specified by supplemental time data for the region.

The valid values are listed in [LDML](https://unicode.org/reports/tr35/#UnicodeHourCycleIdentifier).

**Variants:**
- `H12` - The 12-hour clock used in much of the world. Hours are numbered 1–12.
- `H23` - The 24-hour clock. Hour are numbered 0–23.
- `H11` - Variant of the 12-hour clock, sometimes used in Japan. Hours are numbered 0–11.
- `Clock12` - The 12-hour clock automatically selected based on the locale. Hours are numbered
- `Clock24` - The 24-hour clock automatically selected based on the locale. Hours are numbered

**Methods:**

- `fn as_str(self: &Self) -> &'static str` - A helper function for displaying as a `&str`.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PreferenceKey**
  - `fn unicode_extension_key() -> Option<$crate::extensions::unicode::Key>`
  - `fn try_from_key_value(key: &$crate::extensions::unicode::Key, value: &$crate::extensions::unicode::Value) -> Result<Option<Self>, $crate::preferences::extensions::unicode::errors::PreferencesParseError>`
  - `fn unicode_extension_value(self: &Self) -> Option<$crate::extensions::unicode::Value>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **TryFrom**
  - `fn try_from(value: &$crate::extensions::unicode::Value) -> Result<Self, <Self as >::Error>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



