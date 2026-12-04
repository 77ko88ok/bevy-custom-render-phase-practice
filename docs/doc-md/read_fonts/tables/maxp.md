**read_fonts > tables > maxp**

# Module: tables::maxp

## Contents

**Structs**

- [`Maxp`](#maxp) - [`maxp`](https://docs.microsoft.com/en-us/typography/opentype/spec/maxp)

---

## read_fonts::tables::maxp::Maxp

*Struct*

[`maxp`](https://docs.microsoft.com/en-us/typography/opentype/spec/maxp)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> Version16Dot16` - The version: 0x00005000 for version 0.5, 0x00010000 for version 1.0.
- `fn num_glyphs(self: &Self) -> u16` - The number of glyphs in the font.
- `fn max_points(self: &Self) -> Option<u16>` - Maximum points in a non-composite glyph.
- `fn max_contours(self: &Self) -> Option<u16>` - Maximum contours in a non-composite glyph.
- `fn max_composite_points(self: &Self) -> Option<u16>` - Maximum points in a composite glyph.
- `fn max_composite_contours(self: &Self) -> Option<u16>` - Maximum contours in a composite glyph.
- `fn max_zones(self: &Self) -> Option<u16>` - 1 if instructions do not use the twilight zone (Z0), or 2 if
- `fn max_twilight_points(self: &Self) -> Option<u16>` - Maximum points used in Z0.
- `fn max_storage(self: &Self) -> Option<u16>` - Number of Storage Area locations.
- `fn max_function_defs(self: &Self) -> Option<u16>` - Number of FDEFs, equal to the highest function number + 1.
- `fn max_instruction_defs(self: &Self) -> Option<u16>` - Number of IDEFs.
- `fn max_stack_elements(self: &Self) -> Option<u16>` - Maximum stack depth across Font Program ('fpgm' table), CVT
- `fn max_size_of_instructions(self: &Self) -> Option<u16>` - Maximum byte count for glyph instructions.
- `fn max_component_elements(self: &Self) -> Option<u16>` - Maximum number of components referenced at “top level” for
- `fn max_component_depth(self: &Self) -> Option<u16>` - Maximum levels of recursion; 1 for simple components.
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn num_glyphs_byte_range(self: &Self) -> Range<usize>`
- `fn max_points_byte_range(self: &Self) -> Range<usize>`
- `fn max_contours_byte_range(self: &Self) -> Range<usize>`
- `fn max_composite_points_byte_range(self: &Self) -> Range<usize>`
- `fn max_composite_contours_byte_range(self: &Self) -> Range<usize>`
- `fn max_zones_byte_range(self: &Self) -> Range<usize>`
- `fn max_twilight_points_byte_range(self: &Self) -> Range<usize>`
- `fn max_storage_byte_range(self: &Self) -> Range<usize>`
- `fn max_function_defs_byte_range(self: &Self) -> Range<usize>`
- `fn max_instruction_defs_byte_range(self: &Self) -> Range<usize>`
- `fn max_stack_elements_byte_range(self: &Self) -> Range<usize>`
- `fn max_size_of_instructions_byte_range(self: &Self) -> Range<usize>`
- `fn max_component_elements_byte_range(self: &Self) -> Range<usize>`
- `fn max_component_depth_byte_range(self: &Self) -> Range<usize>`

**Traits:** TopLevelTable

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Default**
  - `fn default() -> Self`



