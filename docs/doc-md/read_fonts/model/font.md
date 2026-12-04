**read_fonts > model > font**

# Module: model::font

## Contents

**Structs**

- [`Font`](#font) - An OpenType or PostScript font.

**Enums**

- [`FontKind`](#fontkind) - The underlying type of a font.

---

## read_fonts::model::font::Font

*Struct*

An OpenType or PostScript font.

This type is internally reference counted, cheaply cloneable and thread
safe.

**Tuple Struct**: `()`

**Methods:**

- `fn new<impl Into<FontSource>>(source: impl Trait, index: u32) -> Result<Self, ReadError>` - Creates a new font from the given source and font index.
- `fn source(self: &Self) -> &FontSource` - Returns the underlying source of font data.
- `fn kind(self: &Self) -> FontKind` - Returns the underlying kind of the font.
- `fn tables(self: &Self) -> &FontTables` - Returns an object that provides access to individual font tables.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::model::font::FontKind

*Enum*

The underlying type of a font.

**Generic Parameters:**
- 'a

**Variants:**
- `Sfnt(&'a FontTables, u32)` - An SFNT-based font represented by a set of tables and an index.
- `Type1(&'a crate::ps::type1::Type1Font)` - An Adobe Type1 font.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



