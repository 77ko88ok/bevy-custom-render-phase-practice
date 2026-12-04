**icu_locale_core > preferences > extensions > unicode > keywords > currency_format**

# Module: preferences::extensions::unicode::keywords::currency_format

## Contents

**Enums**

- [`CurrencyFormatStyle`](#currencyformatstyle) - A Unicode Currency Format Identifier defines a style for currency formatting.

---

## icu_locale_core::preferences::extensions::unicode::keywords::currency_format::CurrencyFormatStyle

*Enum*

A Unicode Currency Format Identifier defines a style for currency formatting.

The valid values are listed in [LDML](https://unicode.org/reports/tr35/#UnicodeCurrencyFormatIdentifier).

**Variants:**
- `Standard` - Negative numbers use the minusSign symbol (the default)
- `Account` - Negative numbers use parentheses or equivalent

**Methods:**

- `fn as_str(self: &Self) -> &'static str` - A helper function for displaying as a `&str`.

**Traits:** Copy, Eq

**Trait Implementations:**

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
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`



