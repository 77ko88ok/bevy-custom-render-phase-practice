**icu_locale_core > preferences > extensions > unicode > keywords > measurement_system**

# Module: preferences::extensions::unicode::keywords::measurement_system

## Contents

**Enums**

- [`MeasurementSystem`](#measurementsystem) - A Unicode Measurement System Identifier defines a preferred measurement system.

---

## icu_locale_core::preferences::extensions::unicode::keywords::measurement_system::MeasurementSystem

*Enum*

A Unicode Measurement System Identifier defines a preferred measurement system.

Specifying "ms" in a locale identifier overrides the default value specified by supplemental measurement system data for the region

The valid values are listed in [LDML](https://unicode.org/reports/tr35/#UnicodeMeasurementSystemIdentifier).

**Variants:**
- `Metric` - Metric System
- `USSystem` - US System of measurement: feet, pints, etc.; pints are 16oz
- `UKSystem` - UK System of measurement: feet, pints, etc.; pints are 20oz

**Methods:**

- `fn as_str(self: &Self) -> &'static str` - A helper function for displaying as a `&str`.

**Traits:** Eq, Copy

**Trait Implementations:**

- **PreferenceKey**
  - `fn unicode_extension_key() -> Option<$crate::extensions::unicode::Key>`
  - `fn try_from_key_value(key: &$crate::extensions::unicode::Key, value: &$crate::extensions::unicode::Value) -> Result<Option<Self>, $crate::preferences::extensions::unicode::errors::PreferencesParseError>`
  - `fn unicode_extension_value(self: &Self) -> Option<$crate::extensions::unicode::Value>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **TryFrom**
  - `fn try_from(value: &$crate::extensions::unicode::Value) -> Result<Self, <Self as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



