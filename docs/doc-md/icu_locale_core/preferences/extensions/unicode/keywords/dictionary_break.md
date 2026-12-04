**icu_locale_core > preferences > extensions > unicode > keywords > dictionary_break**

# Module: preferences::extensions::unicode::keywords::dictionary_break

## Contents

**Structs**

- [`DictionaryBreakScriptExclusions`](#dictionarybreakscriptexclusions) - A Unicode Dictionary Break Exclusion Identifier specifies

---

## icu_locale_core::preferences::extensions::unicode::keywords::dictionary_break::DictionaryBreakScriptExclusions

*Struct*

A Unicode Dictionary Break Exclusion Identifier specifies
scripts to be excluded from dictionary-based text break (for words and lines).

The valid values are of one or more items of type [`Script`](crate::subtags::Script).

✨ *Enabled with the `alloc` Cargo feature.*

**Tuple Struct**: `()`

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **TryFrom**
  - `fn try_from(input: $crate::extensions::unicode::Value) -> Result<Self, <Self as >::Error>`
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



