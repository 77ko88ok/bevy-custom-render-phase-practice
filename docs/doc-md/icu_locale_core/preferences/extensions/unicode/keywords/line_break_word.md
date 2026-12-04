**icu_locale_core > preferences > extensions > unicode > keywords > line_break_word**

# Module: preferences::extensions::unicode::keywords::line_break_word

## Contents

**Enums**

- [`LineBreakWordHandling`](#linebreakwordhandling) - A Unicode Line Break Word Identifier defines preferred line break word handling behavior corresponding to the CSS level 3 word-break option.

---

## icu_locale_core::preferences::extensions::unicode::keywords::line_break_word::LineBreakWordHandling

*Enum*

A Unicode Line Break Word Identifier defines preferred line break word handling behavior corresponding to the CSS level 3 word-break option.

Specifying "lw" in a locale identifier overrides the locale’s default style (which may correspond to "normal" or "keepall").

The valid values are listed in [LDML](https://unicode.org/reports/tr35/#UnicodeLineBreakWordIdentifier).

**Variants:**
- `Normal` - CSS lev 3 word-break=normal, normal script/language behavior for midword breaks
- `BreakAll` - CSS lev 3 word-break=break-all, allow midword breaks unless forbidden by lb setting
- `KeepAll` - CSS lev 3 word-break=keep-all, prohibit midword breaks except for dictionary breaks
- `Phrase` - Prioritize keeping natural phrases (of multiple words) together when breaking,

**Methods:**

- `fn as_str(self: &Self) -> &'static str` - A helper function for displaying as a `&str`.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **TryFrom**
  - `fn try_from(value: &$crate::extensions::unicode::Value) -> Result<Self, <Self as >::Error>`
- **PreferenceKey**
  - `fn unicode_extension_key() -> Option<$crate::extensions::unicode::Key>`
  - `fn try_from_key_value(key: &$crate::extensions::unicode::Key, value: &$crate::extensions::unicode::Value) -> Result<Option<Self>, $crate::preferences::extensions::unicode::errors::PreferencesParseError>`
  - `fn unicode_extension_value(self: &Self) -> Option<$crate::extensions::unicode::Value>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



