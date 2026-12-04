**harfrust > hb > font_funcs**

# Module: hb::font_funcs

## Contents

**Structs**

- [`AdvanceWidthBatch`](#advancewidthbatch) - Safe batch view for glyph id / horizontal-advance updates.
- [`AdvanceWidthBatchIter`](#advancewidthbatchiter)
- [`BuiltinFontFuncs`](#builtinfontfuncs) - Default implementations backed by font tables.
- [`RawAdvanceWidthBatch`](#rawadvancewidthbatch) - Raw C-style view over a batch of glyph ids and advance widths.

**Traits**

- [`FontFuncs`](#fontfuncs) - Customizable font callback surface.

---

## harfrust::hb::font_funcs::AdvanceWidthBatch

*Struct*

Safe batch view for glyph id / horizontal-advance updates.

**Generic Parameters:**
- 'a

**Methods:**

- `fn len(self: &Self) -> usize` - Returns the number of entries in the batch.
- `fn is_empty(self: &Self) -> bool` - Returns true if the batch is empty.
- `fn into_raw(self: Self) -> RawAdvanceWidthBatch` - Returns a raw C-style view over this batch.

**Trait Implementations:**

- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`



## harfrust::hb::font_funcs::AdvanceWidthBatchIter

*Struct*

**Generic Parameters:**
- 'a



## harfrust::hb::font_funcs::BuiltinFontFuncs

*Struct*

Default implementations backed by font tables.

**Generic Parameters:**
- 'a

**Methods:**

- `fn nominal_glyph(self: &Self, c: u32) -> Option<GlyphId>` - Maps a Unicode scalar value to a nominal glyph.
- `fn variant_glyph(self: &Self, c: u32, vs: u32) -> Option<GlyphId>` - Maps a Unicode scalar value and variation selector to a glyph.
- `fn advance_width(self: &Self, glyph: GlyphId) -> i32` - Returns the horizontal advance for a glyph.
- `fn advance_height(self: &Self, glyph: GlyphId) -> i32` - Returns the vertical advance for a glyph.
- `fn vertical_origin(self: &Self, glyph: GlyphId) -> (i32, i32)` - Returns the vertical origin for a glyph.
- `fn extents(self: &Self, glyph: GlyphId) -> Option<GlyphExtents>` - Returns extents for a glyph if available.
- `fn populate_advance_widths(self: &Self, batch: AdvanceWidthBatch)` - Populates horizontal advances for all entries in the batch.



## harfrust::hb::font_funcs::FontFuncs

*Trait*

Customizable font callback surface.

# Metrics scaling

All font metrics returned by these callbacks must be consistent with the
scale factor configured via
[`ShapeOptions::scale`](crate::ShapeOptions::scale).

If no scale is set, values must be in unscaled font units (i.e. the same
coordinate space as the font's `units_per_em`). If a scale is set —
for example `font_size * 64` for FreeType-style 26.6 — then all returned
values must already be in that scaled coordinate space.

**Methods:**

- `nominal_glyph`: Nominal character-to-glyph mapping callback.
- `variant_glyph`: Variation-selector mapping callback.
- `advance_width`: Horizontal advance callback.
- `populate_advance_widths`: Batch horizontal-advance callback.
- `advance_height`: Vertical advance callback.
- `vertical_origin`: Vertical origin callback.
- `extents`: Glyph extents callback.



## harfrust::hb::font_funcs::RawAdvanceWidthBatch

*Struct*

Raw C-style view over a batch of glyph ids and advance widths.

**Fields:**
- `len: usize` - Number of batch entries.
- `gids: *const u32` - Pointer to glyph ids (read-only).
- `advances: *mut i32` - Pointer to horizontal advances (writable).
- `gid_stride: isize` - Byte stride between successive glyph ids.
- `advance_stride: isize` - Byte stride between successive advances.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



