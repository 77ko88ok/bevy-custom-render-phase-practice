**icu_locale_core > preferences > extensions > unicode > keywords > regional_subdivision**

# Module: preferences::extensions::unicode::keywords::regional_subdivision

## Contents

**Structs**

- [`RegionalSubdivision`](#regionalsubdivision) - A Unicode Subdivision Identifier defines a regional subdivision used for locales.

---

## icu_locale_core::preferences::extensions::unicode::keywords::regional_subdivision::RegionalSubdivision

*Struct*

A Unicode Subdivision Identifier defines a regional subdivision used for locales.

The valid values are listed in [LDML](https://unicode.org/reports/tr35/#UnicodeSubdivisionIdentifier).

# Examples

```
use icu::locale::locale;
use icu::locale::extensions::unicode::key;
use icu::locale::preferences::extensions::unicode::keywords::RegionalSubdivision;
use writeable::assert_writeable_eq;

// Texan English
let locale = locale!("en-US-u-sd-ustx");

let normal_region = locale.id.region.unwrap();
let sd_extension_value = locale.extensions.unicode.keywords.get(&key!("sd")).unwrap();
let regional_subdivision = RegionalSubdivision::try_from(sd_extension_value.clone()).unwrap();

assert_writeable_eq!(normal_region, "US");
assert_writeable_eq!(regional_subdivision.region, "US");
assert_writeable_eq!(regional_subdivision.suffix, "tx");
```

The subdivision "true" is not supported; see [CLDR-19163](https://unicode-org.atlassian.net/browse/CLDR-19163):

```
use icu::locale::extensions::unicode::value;
use icu::locale::preferences::extensions::unicode::keywords::RegionalSubdivision;
use icu::locale::preferences::extensions::unicode::errors::PreferencesParseError;
use writeable::assert_writeable_eq;

assert!(matches!(
    RegionalSubdivision::try_from(value!("true")),
    Err(PreferencesParseError::InvalidKeywordValue),
));
```

**Tuple Struct**: `()`

**Traits:** Eq, Copy

**Trait Implementations:**

- **TryFrom**
  - `fn try_from(input: $crate::extensions::unicode::Value) -> Result<Self, <Self as >::Error>`
- **PreferenceKey**
  - `fn unicode_extension_key() -> Option<$crate::extensions::unicode::Key>`
  - `fn try_from_key_value(key: &$crate::extensions::unicode::Key, value: &$crate::extensions::unicode::Value) -> Result<Option<Self>, $crate::preferences::extensions::unicode::errors::PreferencesParseError>`
  - `fn unicode_extension_value(self: &Self) -> Option<$crate::extensions::unicode::Value>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **TryFrom**
  - `fn try_from(input: &$crate::extensions::unicode::Value) -> Result<Self, <Self as >::Error>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



