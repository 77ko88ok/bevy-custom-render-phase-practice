**swash > text > lang**

# Module: text::lang

## Contents

**Structs**

- [`Language`](#language) - Representation of a language and its associated script and region.

**Enums**

- [`Cjk`](#cjk) - Chinese, Japanese and Korean languages.

---

## swash::text::lang::Cjk

*Enum*

Chinese, Japanese and Korean languages.

**Variants:**
- `None`
- `Traditional`
- `Simplified`
- `Japanese`
- `Korean`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## swash::text::lang::Language

*Struct*

Representation of a language and its associated script and region.

**Methods:**

- `fn parse(tag: &str) -> Option<Self>` - Parses a language tag.
- `fn from_opentype(tag: Tag) -> Option<Self>` - Returns the language associated with the specified OpenType language
- `fn language(self: &Self) -> &str` - Returns the language component.
- `fn script(self: &Self) -> Option<&str>` - Returns the script component.
- `fn region(self: &Self) -> Option<&str>` - Returns the region component.
- `fn cjk(self: &Self) -> Cjk` - Returns the CJK language.
- `fn name(self: &Self) -> Option<&'static str>` - Returns the name of the language.
- `fn to_opentype(self: Self) -> Option<Tag>` - Returns the associated OpenType language tag.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



