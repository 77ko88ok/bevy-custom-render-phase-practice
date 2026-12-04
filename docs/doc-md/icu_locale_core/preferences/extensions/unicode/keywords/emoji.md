**icu_locale_core > preferences > extensions > unicode > keywords > emoji**

# Module: preferences::extensions::unicode::keywords::emoji

## Contents

**Enums**

- [`EmojiPresentationStyle`](#emojipresentationstyle) - A Unicode Emoji Presentation Style Identifier

---

## icu_locale_core::preferences::extensions::unicode::keywords::emoji::EmojiPresentationStyle

*Enum*

A Unicode Emoji Presentation Style Identifier

It specifies a request for the preferred emoji
presentation style. This can be used as part of the value for an HTML lang attribute,
for example `<html lang="sr-Latn-u-em-emoji">`.
The valid values are listed in [LDML](https://unicode.org/reports/tr35/#UnicodeEmojiPresentationStyleIdentifier).

**Variants:**
- `Emoji` - Use an emoji presentation for emoji characters if possible
- `Text` - Use a text presentation for emoji characters if possible
- `Default` - Use the default presentation for emoji characters as specified in UTR #51 Presentation Style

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



