**parley > layout > glyph**

# Module: layout::glyph

## Contents

**Structs**

- [`Glyph`](#glyph) - Glyph with an offset and advance.

---

## parley::layout::glyph::Glyph

*Struct*

Glyph with an offset and advance.

**Fields:**
- `id: u32`
- `style_index: u16`
- `x: f32`
- `y: f32`
- `advance: f32`

**Methods:**

- `fn style_index(self: &Self) -> usize` - Returns the index into the layout style collection.

**Traits:** Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



