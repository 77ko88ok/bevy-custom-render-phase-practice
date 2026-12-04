**read_fonts > tables > hvar**

# Module: tables::hvar

## Contents

**Structs**

- [`Hvar`](#hvar) - The [HVAR (Horizontal Metrics Variations)](https://docs.microsoft.com/en-us/typography/opentype/spec/hvar) table

---

## read_fonts::tables::hvar::Hvar

*Struct*

The [HVAR (Horizontal Metrics Variations)](https://docs.microsoft.com/en-us/typography/opentype/spec/hvar) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> MajorMinor` - Major version number of the horizontal metrics variations table — set to 1.
- `fn item_variation_store_offset(self: &Self) -> Offset32` - Offset in bytes from the start of this table to the item variation store table.
- `fn item_variation_store(self: &Self) -> Result<ItemVariationStore<'a>, ReadError>` - Attempt to resolve [`item_variation_store_offset`][Self::item_variation_store_offset].
- `fn advance_width_mapping_offset(self: &Self) -> Nullable<Offset32>` - Offset in bytes from the start of this table to the delta-set index mapping for advance widths (may be NULL).
- `fn advance_width_mapping(self: &Self) -> Option<Result<DeltaSetIndexMap<'a>, ReadError>>` - Attempt to resolve [`advance_width_mapping_offset`][Self::advance_width_mapping_offset].
- `fn lsb_mapping_offset(self: &Self) -> Nullable<Offset32>` - Offset in bytes from the start of this table to the delta-set index mapping for left side bearings (may be NULL).
- `fn lsb_mapping(self: &Self) -> Option<Result<DeltaSetIndexMap<'a>, ReadError>>` - Attempt to resolve [`lsb_mapping_offset`][Self::lsb_mapping_offset].
- `fn rsb_mapping_offset(self: &Self) -> Nullable<Offset32>` - Offset in bytes from the start of this table to the delta-set index mapping for right side bearings (may be NULL).
- `fn rsb_mapping(self: &Self) -> Option<Result<DeltaSetIndexMap<'a>, ReadError>>` - Attempt to resolve [`rsb_mapping_offset`][Self::rsb_mapping_offset].
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn item_variation_store_offset_byte_range(self: &Self) -> Range<usize>`
- `fn advance_width_mapping_offset_byte_range(self: &Self) -> Range<usize>`
- `fn lsb_mapping_offset_byte_range(self: &Self) -> Range<usize>`
- `fn rsb_mapping_offset_byte_range(self: &Self) -> Range<usize>`
- `fn advance_width_delta(self: &Self, glyph_id: GlyphId, coords: &[F2Dot14]) -> Result<Fixed, ReadError>` - Returns the advance width delta for the specified glyph identifier and
- `fn lsb_delta(self: &Self, glyph_id: GlyphId, coords: &[F2Dot14]) -> Result<Fixed, ReadError>` - Returns the left side bearing delta for the specified glyph identifier and
- `fn rsb_delta(self: &Self, glyph_id: GlyphId, coords: &[F2Dot14]) -> Result<Fixed, ReadError>` - Returns the left side bearing delta for the specified glyph identifier and

**Traits:** TopLevelTable

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



