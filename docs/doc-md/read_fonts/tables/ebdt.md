**read_fonts > tables > ebdt**

# Module: tables::ebdt

## Contents

**Structs**

- [`Ebdt`](#ebdt) - The [Embedded Bitmap Data](https://learn.microsoft.com/en-us/typography/opentype/spec/ebdt) table

---

## read_fonts::tables::ebdt::Ebdt

*Struct*

The [Embedded Bitmap Data](https://learn.microsoft.com/en-us/typography/opentype/spec/ebdt) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn major_version(self: &Self) -> u16` - Major version of the EBDT table, = 2.
- `fn minor_version(self: &Self) -> u16` - Minor version of EBDT table, = 0.
- `fn major_version_byte_range(self: &Self) -> Range<usize>`
- `fn minor_version_byte_range(self: &Self) -> Range<usize>`
- `fn data(self: &Self, location: &BitmapLocation) -> Result<BitmapData<'a>, ReadError>`

**Traits:** TopLevelTable

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



