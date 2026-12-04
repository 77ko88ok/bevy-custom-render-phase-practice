**icu_locale_core > preferences > extensions > unicode > keywords > numbering_system**

# Module: preferences::extensions::unicode::keywords::numbering_system

## Contents

**Structs**

- [`NumberingSystem`](#numberingsystem) - A Unicode Number System Identifier defines a type of number system.

---

## icu_locale_core::preferences::extensions::unicode::keywords::numbering_system::NumberingSystem

*Struct*

A Unicode Number System Identifier defines a type of number system.

The valid values are listed in [LDML](https://unicode.org/reports/tr35/#UnicodeNumberSystemIdentifier).

**Tuple Struct**: `()`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **TryFrom**
  - `fn try_from(input: &$crate::extensions::unicode::Value) -> Result<Self, <Self as >::Error>`
- **PreferenceKey**
  - `fn unicode_extension_key() -> Option<$crate::extensions::unicode::Key>`
  - `fn try_from_key_value(key: &$crate::extensions::unicode::Key, value: &$crate::extensions::unicode::Value) -> Result<Option<Self>, $crate::preferences::extensions::unicode::errors::PreferencesParseError>`
  - `fn unicode_extension_value(self: &Self) -> Option<$crate::extensions::unicode::Value>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **TryFrom**
  - `fn try_from(input: $crate::extensions::unicode::Value) -> Result<Self, <Self as >::Error>`



