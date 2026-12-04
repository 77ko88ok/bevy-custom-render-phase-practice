**parlance > language**

# Module: language

## Contents

**Structs**

- [`Language`](#language) - A compact, zero-allocation language tag.

**Enums**

- [`ParseLanguageError`](#parselanguageerror) - An error returned when parsing a [`Language`] fails.

---

## parlance::language::Language

*Struct*

A compact, zero-allocation language tag.

Parses the `language [-script] [-region]` prefix of a BCP 47 language tag.

This type captures only the `language` + optional `script` + optional `region` subtags from a
BCP 47 language tag. Parsing is case-insensitive; output is normalized to:
- language: 2–3 lowercase letters (e.g. `EN` → `en`)
- script: 4 titlecase letters (e.g. `LATN` → `Latn`)
- region: 2 uppercase letters or 3 digits (e.g. `us` → `US`, `419` → `419`)

Trailing subtags (variants, extensions, private use) are validated for basic structural
conformance but discarded. Extended language subtags (`extlang`) are not supported and will
error.

**Methods:**

- `fn parse(s: &str) -> Result<Self, ParseLanguageError>` - Parses a language tag, keeping only language/script/region.
- `fn parse_prefix(s: &str) -> Result<(Self, &str), ParseLanguageError>` - Parses the `language[-Script][-REGION]` prefix of a tag, returning the remainder.
- `fn as_str(self: &Self) -> &str` - Returns the canonical string form (`language[-Script][-REGION]`).
- `fn language(self: &Self) -> &str` - Returns the primary language subtag (lowercase).
- `fn script(self: &Self) -> Option<&str>` - Returns the script subtag (titlecase), if present.
- `fn region(self: &Self) -> Option<&str>` - Returns the region subtag (uppercase or digits), if present.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## parlance::language::ParseLanguageError

*Enum*

An error returned when parsing a [`Language`] fails.

**Variants:**
- `InvalidLanguage` - The input did not contain a valid primary language subtag.
- `InvalidScript` - The script subtag was malformed or appeared in an invalid position.
- `InvalidRegion` - The region subtag was malformed or appeared in an invalid position.
- `InvalidSubtag` - The tag contained an invalid or unsupported subtag sequence.

**Traits:** Copy, Eq, Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



