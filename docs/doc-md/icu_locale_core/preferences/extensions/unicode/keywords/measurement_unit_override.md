**icu_locale_core > preferences > extensions > unicode > keywords > measurement_unit_override**

# Module: preferences::extensions::unicode::keywords::measurement_unit_override

## Contents

**Enums**

- [`MeasurementUnitOverride`](#measurementunitoverride) - A Measurement Unit Preference Override defines an override for measurement unit preference.

---

## icu_locale_core::preferences::extensions::unicode::keywords::measurement_unit_override::MeasurementUnitOverride

*Enum*

A Measurement Unit Preference Override defines an override for measurement unit preference.

The valid values are listed in [LDML](https://unicode.org/reports/tr35/#MeasurementUnitPreferenceOverride).

**Variants:**
- `Celsius` - Celsius as temperature unit
- `Kelvin` - Kelvin as temperature unit
- `Fahrenheit` - Fahrenheit as temperature unit

**Methods:**

- `fn as_str(self: &Self) -> &'static str` - A helper function for displaying as a `&str`.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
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



