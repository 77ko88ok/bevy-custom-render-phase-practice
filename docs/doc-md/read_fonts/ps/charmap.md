**read_fonts > ps > charmap**

# Module: ps::charmap

## Contents

**Structs**

- [`Charmap`](#charmap) - A Unicode charmap built from glyph names.
- [`Iter`](#iter) - Iterator for a character map.

---

## read_fonts::ps::charmap::Charmap

*Struct*

A Unicode charmap built from glyph names.

**Methods:**

- `fn map<impl Into<u32>>(self: &Self, ch: impl Trait) -> Option<GlyphId>` - Returns the glyph id for the given character.
- `fn iter(self: &Self) -> Iter`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## read_fonts::ps::charmap::Iter

*Struct*

Iterator for a character map.

**Generic Parameters:**
- 'a

**Tuple Struct**: `()`

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



