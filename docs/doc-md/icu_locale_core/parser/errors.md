**icu_locale_core > parser > errors**

# Module: parser::errors

## Contents

**Enums**

- [`ParseError`](#parseerror) - List of parser errors that can be generated

---

## icu_locale_core::parser::errors::ParseError

*Enum*

List of parser errors that can be generated
while parsing [`LanguageIdentifier`](crate::LanguageIdentifier), [`Locale`](crate::Locale),
[`subtags`](crate::subtags) or [`extensions`](crate::extensions).

**Variants:**
- `InvalidLanguage` - Invalid language subtag.
- `InvalidSubtag` - Invalid script, region or variant subtag.
- `InvalidExtension` - Invalid extension subtag.
- `DuplicatedExtension` - Duplicated extension.

**Traits:** Copy, Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



