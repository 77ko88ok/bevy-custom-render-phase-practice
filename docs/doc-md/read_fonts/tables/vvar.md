**read_fonts > tables > vvar**

# Module: tables::vvar

## Contents

**Structs**

- [`Vvar`](#vvar) - The [VVAR (Vertical Metrics Variations)](https://docs.microsoft.com/en-us/typography/opentype/spec/vvar) table

---

## read_fonts::tables::vvar::Vvar

*Struct*

The [VVAR (Vertical Metrics Variations)](https://docs.microsoft.com/en-us/typography/opentype/spec/vvar) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn advance_height_delta(self: &Self, glyph_id: GlyphId, coords: &[F2Dot14]) -> Result<Fixed, ReadError>` - Returns the advance height delta for the specified glyph identifier and
- `fn tsb_delta(self: &Self, glyph_id: GlyphId, coords: &[F2Dot14]) -> Result<Fixed, ReadError>` - Returns the top side bearing delta for the specified glyph identifier and
- `fn bsb_delta(self: &Self, glyph_id: GlyphId, coords: &[F2Dot14]) -> Result<Fixed, ReadError>` - Returns the bottom side bearing delta for the specified glyph identifier and
- `fn v_org_delta(self: &Self, glyph_id: GlyphId, coords: &[F2Dot14]) -> Result<Fixed, ReadError>` - Returns the vertical origin delta for the specified glyph identifier and
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> MajorMinor` - Major version number of the horizontal metrics variations table — set to 1.
- `fn item_variation_store_offset(self: &Self) -> Offset32` - Offset in bytes from the start of this table to the item variation store table.
- `fn item_variation_store(self: &Self) -> Result<ItemVariationStore<'a>, ReadError>` - Attempt to resolve [`item_variation_store_offset`][Self::item_variation_store_offset].
- `fn advance_height_mapping_offset(self: &Self) -> Nullable<Offset32>` - Offset in bytes from the start of this table to the delta-set index mapping for advance heights (may be NULL).
- `fn advance_height_mapping(self: &Self) -> Option<Result<DeltaSetIndexMap<'a>, ReadError>>` - Attempt to resolve [`advance_height_mapping_offset`][Self::advance_height_mapping_offset].
- `fn tsb_mapping_offset(self: &Self) -> Nullable<Offset32>` - Offset in bytes from the start of this table to the delta-set index mapping for top side bearings (may be NULL).
- `fn tsb_mapping(self: &Self) -> Option<Result<DeltaSetIndexMap<'a>, ReadError>>` - Attempt to resolve [`tsb_mapping_offset`][Self::tsb_mapping_offset].
- `fn bsb_mapping_offset(self: &Self) -> Nullable<Offset32>` - Offset in bytes from the start of this table to the delta-set index mapping for bottom side bearings (may be NULL).
- `fn bsb_mapping(self: &Self) -> Option<Result<DeltaSetIndexMap<'a>, ReadError>>` - Attempt to resolve [`bsb_mapping_offset`][Self::bsb_mapping_offset].
- `fn v_org_mapping_offset(self: &Self) -> Nullable<Offset32>` - Offset in bytes from the start of this table to the delta-set index mapping for Y coordinates of vertical origins (may be NULL).
- `fn v_org_mapping(self: &Self) -> Option<Result<DeltaSetIndexMap<'a>, ReadError>>` - Attempt to resolve [`v_org_mapping_offset`][Self::v_org_mapping_offset].
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn item_variation_store_offset_byte_range(self: &Self) -> Range<usize>`
- `fn advance_height_mapping_offset_byte_range(self: &Self) -> Range<usize>`
- `fn tsb_mapping_offset_byte_range(self: &Self) -> Range<usize>`
- `fn bsb_mapping_offset_byte_range(self: &Self) -> Range<usize>`
- `fn v_org_mapping_offset_byte_range(self: &Self) -> Range<usize>`

**Traits:** TopLevelTable

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



