**read_fonts > tables > kern**

# Module: tables::kern

## Contents

**Structs**

- [`AatKern`](#aatkern) - The Apple Advanced Typography [kerning](https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6kern.html) table.
- [`AatSubtable`](#aatsubtable) - A subtable in an AAT `kern` table.
- [`OtKern`](#otkern) - The OpenType [kerning](https://learn.microsoft.com/en-us/typography/opentype/spec/kern) table.
- [`OtSubtable`](#otsubtable) - A subtable in an OT `kern` table.
- [`Subtable0`](#subtable0) - The type 0 `kern` subtable.
- [`Subtable2`](#subtable2) - The type 2 `kern` subtable.
- [`Subtable2ClassTable`](#subtable2classtable) - Class table for the type 2 `kern` subtable.
- [`Subtable3`](#subtable3) - The type 3 'kern' subtable.

**Enums**

- [`Kern`](#kern) - The kerning table.
- [`Subtable`](#subtable) - A subtable in the `kern` table.
- [`SubtableKind`](#subtablekind) - The various `kern` subtable formats.

---

## read_fonts::tables::kern::AatKern

*Struct*

The Apple Advanced Typography [kerning](https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6kern.html) table.

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> MajorMinor` - The version number of the kerning table (0x00010000 for the current version).
- `fn n_tables(self: &Self) -> u32` - The number of subtables included in the kerning table.
- `fn subtable_data(self: &Self) -> &'a [u8]` - Data for subtables, immediately following the header.
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn n_tables_byte_range(self: &Self) -> Range<usize>`
- `fn subtable_data_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::kern::AatSubtable

*Struct*

A subtable in an AAT `kern` table.

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn length(self: &Self) -> u32` - The length of this subtable in bytes, including this header.
- `fn coverage(self: &Self) -> u16` - Circumstances under which this table is used.
- `fn tuple_index(self: &Self) -> u16` - The tuple index (used for variations fonts). This value specifies which tuple this subtable covers.
- `fn data(self: &Self) -> &'a [u8]` - Subtable specific data.
- `fn length_byte_range(self: &Self) -> Range<usize>`
- `fn coverage_byte_range(self: &Self) -> Range<usize>`
- `fn tuple_index_byte_range(self: &Self) -> Range<usize>`
- `fn data_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::kern::Kern

*Enum*

The kerning table.

**Generic Parameters:**
- 'a

**Variants:**
- `Ot(OtKern<'a>)`
- `Aat(AatKern<'a>)`

**Methods:**

- `fn subtables(self: &Self) -> impl Trait` - Returns an iterator over all of the subtables in this `kern` table.

**Traits:** TopLevelTable

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::kern::OtKern

*Struct*

The OpenType [kerning](https://learn.microsoft.com/en-us/typography/opentype/spec/kern) table.

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> u16` - Table version number—set to 0.
- `fn n_tables(self: &Self) -> u16` - Number of subtables in the kerning table.
- `fn subtable_data(self: &Self) -> &'a [u8]` - Data for subtables, immediately following the header.
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn n_tables_byte_range(self: &Self) -> Range<usize>`
- `fn subtable_data_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::kern::OtSubtable

*Struct*

A subtable in an OT `kern` table.

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> u16` - Kern subtable version number-- set to 0.
- `fn length(self: &Self) -> u16` - The length of this subtable in bytes, including this header.
- `fn coverage(self: &Self) -> u16` - Circumstances under which this table is used.
- `fn data(self: &Self) -> &'a [u8]` - Subtable specific data.
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn length_byte_range(self: &Self) -> Range<usize>`
- `fn coverage_byte_range(self: &Self) -> Range<usize>`
- `fn data_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::kern::Subtable

*Enum*

A subtable in the `kern` table.

**Generic Parameters:**
- 'a

**Variants:**
- `Ot(OtSubtable<'a>)`
- `Aat(AatSubtable<'a>)`

**Methods:**

- `fn is_vertical(self: &Self) -> bool` - True if the table has vertical kerning values.
- `fn is_horizontal(self: &Self) -> bool` - True if the table has horizontal kerning values.
- `fn is_cross_stream(self: &Self) -> bool` - True if the table has cross-stream kerning values.
- `fn is_variable(self: &Self) -> bool` - True if the table has variation kerning values.
- `fn is_state_machine(self: &Self) -> bool` - True if the table is represented by a state machine.
- `fn kind(self: &Self) -> Result<SubtableKind<'a>, ReadError>` - Returns an enum representing the actual subtable data.

**Traits:** ReadArgs

**Trait Implementations:**

- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &<Self as >::Args) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::kern::Subtable0

*Struct*

The type 0 `kern` subtable.

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn n_pairs(self: &Self) -> u16` - The number of kerning pairs in this subtable.
- `fn search_range(self: &Self) -> u16` - The largest power of two less than or equal to the value of nPairs, multiplied by the size in bytes of an entry in the subtable.
- `fn entry_selector(self: &Self) -> u16` - This is calculated as log2 of the largest power of two less than or equal to the value of nPairs. This value indicates how many iterations of the search loop have to be made. For example, in a list of eight items, there would be three iterations of the loop.
- `fn range_shift(self: &Self) -> u16` - The value of nPairs minus the largest power of two less than or equal to nPairs. This is multiplied by the size in bytes of an entry in the table.
- `fn pairs(self: &Self) -> &'a [Subtable0Pair]` - Kerning records.
- `fn n_pairs_byte_range(self: &Self) -> Range<usize>`
- `fn search_range_byte_range(self: &Self) -> Range<usize>`
- `fn entry_selector_byte_range(self: &Self) -> Range<usize>`
- `fn range_shift_byte_range(self: &Self) -> Range<usize>`
- `fn pairs_byte_range(self: &Self) -> Range<usize>`
- `fn kerning(self: &Self, left: GlyphId, right: GlyphId) -> Option<i32>` - Returns the kerning adjustment for the given pair.

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::kern::Subtable2

*Struct*

The type 2 `kern` subtable.

**Generic Parameters:**
- 'a

**Fields:**
- `data: FontData<'a>`
- `header_len: usize` - Size of the header of the containing subtable.
- `left_offset_table: Subtable2ClassTable<'a>` - Left-hand offset table.
- `right_offset_table: Subtable2ClassTable<'a>` - Right-hand offset table.
- `array_offset: usize` - Offset to kerning value array.

**Methods:**

- `fn kerning(self: &Self, left: GlyphId, right: GlyphId) -> Option<i32>` - Returns the kerning adjustment for the given pair.

**Traits:** ReadArgs

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &<Self as >::Args) -> Result<Self, ReadError>`



## read_fonts::tables::kern::Subtable2ClassTable

*Struct*

Class table for the type 2 `kern` subtable.

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn first_glyph(self: &Self) -> GlyphId16` - First glyph in class range.
- `fn n_glyphs(self: &Self) -> u16` - Number of glyph in class range.
- `fn offsets(self: &Self) -> &'a [BigEndian<u16>]` - The offsets array for all of the glyphs in the range.
- `fn first_glyph_byte_range(self: &Self) -> Range<usize>`
- `fn n_glyphs_byte_range(self: &Self) -> Range<usize>`
- `fn offsets_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::kern::Subtable3

*Struct*

The type 3 'kern' subtable.

**Generic Parameters:**
- 'a

**Methods:**

- `fn kerning(self: &Self, left: GlyphId, right: GlyphId) -> Option<i32>` - Returns the kerning adjustment for the given pair.
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn glyph_count(self: &Self) -> u16` - The number of glyphs in this font.
- `fn kern_value_count(self: &Self) -> u8` - The number of kerning values.
- `fn left_class_count(self: &Self) -> u8` - The number of left-hand classes.
- `fn right_class_count(self: &Self) -> u8` - The number of right-hand classes.
- `fn flags(self: &Self) -> u8` - Set to zero (reserved for future use).
- `fn kern_value(self: &Self) -> &'a [BigEndian<i16>]` - The kerning values.
- `fn left_class(self: &Self) -> &'a [u8]` - The left-hand classes.
- `fn right_class(self: &Self) -> &'a [u8]` - The right-hand classes.
- `fn kern_index(self: &Self) -> &'a [u8]` - The indices into the kernValue array.
- `fn glyph_count_byte_range(self: &Self) -> Range<usize>`
- `fn kern_value_count_byte_range(self: &Self) -> Range<usize>`
- `fn left_class_count_byte_range(self: &Self) -> Range<usize>`
- `fn right_class_count_byte_range(self: &Self) -> Range<usize>`
- `fn flags_byte_range(self: &Self) -> Range<usize>`
- `fn kern_value_byte_range(self: &Self) -> Range<usize>`
- `fn left_class_byte_range(self: &Self) -> Range<usize>`
- `fn right_class_byte_range(self: &Self) -> Range<usize>`
- `fn kern_index_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::kern::SubtableKind

*Enum*

The various `kern` subtable formats.

**Generic Parameters:**
- 'a

**Variants:**
- `Format0(Subtable0<'a>)`
- `Format1(super::aat::StateTable<'a>)`
- `Format2(Subtable2<'a>)`
- `Format3(Subtable3<'a>)`

**Traits:** ReadArgs

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &<Self as >::Args) -> Result<Self, ReadError>`



