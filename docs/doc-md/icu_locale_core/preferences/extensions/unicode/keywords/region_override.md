**icu_locale_core > preferences > extensions > unicode > keywords > region_override**

# Module: preferences::extensions::unicode::keywords::region_override

## Contents

**Structs**

- [`RegionOverride`](#regionoverride) - A Region Override specifies an alternate region to use for obtaining certain region-specific default values.

---

## icu_locale_core::preferences::extensions::unicode::keywords::region_override::RegionOverride

*Struct*

A Region Override specifies an alternate region to use for obtaining certain region-specific default values.

The valid values are listed in [LDML](https://unicode.org/reports/tr35/#RegionOverride).

# Examples

```
use icu::locale::locale;
use icu::locale::extensions::unicode::key;
use icu::locale::preferences::extensions::unicode::keywords::RegionOverride;
use writeable::assert_writeable_eq;

// American English with British user preferences
let locale = locale!("en-US-u-rg-gbzzzz");

let normal_region = locale.id.region.unwrap();
let rg_extension_value = locale.extensions.unicode.keywords.get(&key!("rg")).unwrap();
let region_override = RegionOverride::try_from(rg_extension_value.clone()).unwrap();

assert_writeable_eq!(normal_region, "US");
assert_writeable_eq!(region_override.region, "GB");
assert_writeable_eq!(region_override.suffix, "zzzz");
```

**Tuple Struct**: `()`

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PreferenceKey**
  - `fn unicode_extension_key() -> Option<$crate::extensions::unicode::Key>`
  - `fn try_from_key_value(key: &$crate::extensions::unicode::Key, value: &$crate::extensions::unicode::Value) -> Result<Option<Self>, $crate::preferences::extensions::unicode::errors::PreferencesParseError>`
  - `fn unicode_extension_value(self: &Self) -> Option<$crate::extensions::unicode::Value>`
- **TryFrom**
  - `fn try_from(input: &$crate::extensions::unicode::Value) -> Result<Self, <Self as >::Error>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **TryFrom**
  - `fn try_from(input: $crate::extensions::unicode::Value) -> Result<Self, <Self as >::Error>`



