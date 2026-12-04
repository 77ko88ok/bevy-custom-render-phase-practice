**icu_locale_core > preferences > extensions > unicode > keywords > collation**

# Module: preferences::extensions::unicode::keywords::collation

## Contents

**Enums**

- [`CollationCaseFirst`](#collationcasefirst) - Collation parameter key for ordering by case.
- [`CollationNumericOrdering`](#collationnumericordering) - Collation parameter key for numeric handling.
- [`CollationType`](#collationtype) - A Unicode Collation Identifier defines a type of collation (sort order).

---

## icu_locale_core::preferences::extensions::unicode::keywords::collation::CollationCaseFirst

*Enum*

Collation parameter key for ordering by case.

If set to upper, causes upper case to sort before lower case. If set to lower, causes lower case to sort before upper case.
Useful for locales that have already supported ordering but require different order of cases. Affects case and tertiary levels.

The defails see [LDML](https://unicode.org/reports/tr35/tr35-collation.html#Case_Parameters).

**Variants:**
- `Upper` - Upper case to be sorted before lower case
- `Lower` - Lower case to be sorted before upper case
- `False` - No special case ordering

**Methods:**

- `fn as_str(self: &Self) -> &'static str` - A helper function for displaying as a `&str`.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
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



## icu_locale_core::preferences::extensions::unicode::keywords::collation::CollationNumericOrdering

*Enum*

Collation parameter key for numeric handling.

If set to on, any sequence of Decimal Digits (`General_Category = Nd` in the UAX44) is sorted at a primary level with
its numeric value. For example, "1" < "2" < "10". The computed primary weights are all at the start of the digit
reordering group.

**Variants:**
- `True` - A sequence of decimal digits is sorted at primary level with its numeric value
- `False` - No special handling for numeric ordering

**Methods:**

- `fn as_str(self: &Self) -> &'static str` - A helper function for displaying as a `&str`.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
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
- **Default**
  - `fn default() -> Self`



## icu_locale_core::preferences::extensions::unicode::keywords::collation::CollationType

*Enum*

A Unicode Collation Identifier defines a type of collation (sort order).

The valid values are listed in [LDML](https://unicode.org/reports/tr35/#UnicodeCollationIdentifier).

**Variants:**
- `Compat` - A previous version of the ordering, for compatibility
- `Dict` - Dictionary style ordering (such as in Sinhala)
- `Ducet` - The default Unicode collation element table order
- `Emoji` - Recommended ordering for emoji characters
- `Eor` - European ordering rules
- `Phonebk` - Phonebook style ordering (such as in German)
- `Phonetic` - Phonetic ordering (sorting based on pronunciation)
- `Pinyin` - Pinyin ordering for Latin and for CJK characters (used in Chinese)
- `Search` - Special collation type for string search
- `Searchjl` - Special collation type for Korean initial consonant search
- `Standard` - Default ordering for each language
- `Stroke` - Pinyin ordering for Latin, stroke order for CJK characters (used in Chinese)
- `Trad` - Traditional style ordering (such as in Spanish)
- `Unihan` - Pinyin ordering for Latin, Unihan radical-stroke ordering for CJK characters (used in Chinese)
- `Zhuyin` - Pinyin ordering for Latin, zhuyin order for Bopomofo and CJK characters (used in Chinese)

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



