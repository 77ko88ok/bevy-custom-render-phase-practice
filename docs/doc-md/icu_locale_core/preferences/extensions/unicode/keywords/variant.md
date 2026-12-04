**icu_locale_core > preferences > extensions > unicode > keywords > variant**

# Module: preferences::extensions::unicode::keywords::variant

## Contents

**Enums**

- [`CommonVariantType`](#commonvarianttype) - A Unicode Variant Identifier defines a special variant used for locales.

---

## icu_locale_core::preferences::extensions::unicode::keywords::variant::CommonVariantType

*Enum*

A Unicode Variant Identifier defines a special variant used for locales.

The valid values are listed in [LDML](https://unicode.org/reports/tr35/#UnicodeVariantIdentifier).

**Variants:**
- `Posix` - POSIX style locale variant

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
- **TryFrom**
  - `fn try_from(value: &$crate::extensions::unicode::Value) -> Result<Self, <Self as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



