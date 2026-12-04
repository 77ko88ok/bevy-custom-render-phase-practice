**read_fonts > tables > eblc**

# Module: tables::eblc

## Contents

**Structs**

- [`Eblc`](#eblc) - The [Embedded Bitmap Location](https://learn.microsoft.com/en-us/typography/opentype/spec/eblc) table

---

## read_fonts::tables::eblc::Eblc

*Struct*

The [Embedded Bitmap Location](https://learn.microsoft.com/en-us/typography/opentype/spec/eblc) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn major_version(self: &Self) -> u16` - Major version of the EBLC table, = 2.
- `fn minor_version(self: &Self) -> u16` - Minor version of EBLC table, = 0.
- `fn num_sizes(self: &Self) -> u32` - Number of BitmapSize records.
- `fn bitmap_sizes(self: &Self) -> &'a [BitmapSize]` - BitmapSize records array.
- `fn major_version_byte_range(self: &Self) -> Range<usize>`
- `fn minor_version_byte_range(self: &Self) -> Range<usize>`
- `fn num_sizes_byte_range(self: &Self) -> Range<usize>`
- `fn bitmap_sizes_byte_range(self: &Self) -> Range<usize>`

**Traits:** TopLevelTable

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



