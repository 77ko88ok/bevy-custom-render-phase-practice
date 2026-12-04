**icu_locale_core > preferences > extensions > unicode > errors**

# Module: preferences::extensions::unicode::errors

## Contents

**Enums**

- [`PreferencesParseError`](#preferencesparseerror) - Error returned by parsers of unicode extensions as preferences.

---

## icu_locale_core::preferences::extensions::unicode::errors::PreferencesParseError

*Enum*

Error returned by parsers of unicode extensions as preferences.

**Variants:**
- `InvalidKeywordValue` - The given keyword value is not a valid preference variant.

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



