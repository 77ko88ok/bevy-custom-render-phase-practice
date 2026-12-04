**icu_locale_core > preferences > extensions > unicode > keywords > line_break**

# Module: preferences::extensions::unicode::keywords::line_break

## Contents

**Enums**

- [`LineBreakStyle`](#linebreakstyle) - A Unicode Line Break Style Identifier defines a preferred line break style corresponding to the CSS level 3 line-break option.

---

## icu_locale_core::preferences::extensions::unicode::keywords::line_break::LineBreakStyle

*Enum*

A Unicode Line Break Style Identifier defines a preferred line break style corresponding to the CSS level 3 line-break option.

Specifying "lb" in a locale identifier overrides the locale’s default style
(which may correspond to "normal" or "strict").

The valid values are listed in [LDML](https://unicode.org/reports/tr35/#UnicodeLineBreakStyleIdentifier).

**Variants:**
- `Strict` - CSS level 3 line-break=strict, e.g. treat CJ as NS
- `Normal` - CSS level 3 line-break=normal, e.g. treat CJ as ID, break before hyphens for ja,zh
- `Loose` - CSS lev 3 line-break=loose

**Methods:**

- `fn as_str(self: &Self) -> &'static str` - A helper function for displaying as a `&str`.

**Traits:** Eq, Copy

**Trait Implementations:**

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
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **TryFrom**
  - `fn try_from(value: &$crate::extensions::unicode::Value) -> Result<Self, <Self as >::Error>`



