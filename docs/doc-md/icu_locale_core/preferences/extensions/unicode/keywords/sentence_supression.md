**icu_locale_core > preferences > extensions > unicode > keywords > sentence_supression**

# Module: preferences::extensions::unicode::keywords::sentence_supression

## Contents

**Enums**

- [`SentenceBreakSupressions`](#sentencebreaksupressions) - A Unicode Sentence Break Suppressions Identifier defines a set of data to be used for suppressing certain

---

## icu_locale_core::preferences::extensions::unicode::keywords::sentence_supression::SentenceBreakSupressions

*Enum*

A Unicode Sentence Break Suppressions Identifier defines a set of data to be used for suppressing certain
sentence breaks that would otherwise be found by UAX #14 rules.

The valid values are listed in [LDML](https://unicode.org/reports/tr35/#UnicodeSentenceBreakSuppressionsIdentifier).

**Variants:**
- `None` - Don’t use sentence break suppressions data (the default)
- `Standard` - Use sentence break suppressions data of type "standard"

**Methods:**

- `fn as_str(self: &Self) -> &'static str` - A helper function for displaying as a `&str`.

**Traits:** Copy, Eq

**Trait Implementations:**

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
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



