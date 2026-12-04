**read_fonts > model > font > format**

# Module: model::font::format

## Contents

**Enums**

- [`FontFormat`](#fontformat) - Format for a blob of font data.

---

## read_fonts::model::font::format::FontFormat

*Enum*

Format for a blob of font data.

**Variants:**
- `Sfnt(u32)` - An [SFNT](https://en.wikipedia.org/wiki/SFNT)-based font, which includes
- `Type1` - A Type1 font.
- `Cff(u32)` - A pure CFF font.

**Methods:**

- `fn new(data: &[u8]) -> Option<Self>` - Returns the format of the font data in the given buffer.
- `fn is_sfnt(self: &Self) -> bool` - Returns true if this is an SFNT-based font.
- `fn num_fonts(self: &Self) -> u32` - Returns the number of available fonts.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



