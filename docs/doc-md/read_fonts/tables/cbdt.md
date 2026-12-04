**read_fonts > tables > cbdt**

# Module: tables::cbdt

## Contents

**Structs**

- [`Cbdt`](#cbdt) - The [Color Bitmap Data](https://learn.microsoft.com/en-us/typography/opentype/spec/cbdt) table

---

## read_fonts::tables::cbdt::Cbdt

*Struct*

The [Color Bitmap Data](https://learn.microsoft.com/en-us/typography/opentype/spec/cbdt) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn major_version(self: &Self) -> u16` - Major version of the CBDT table, = 3.
- `fn minor_version(self: &Self) -> u16` - Minor version of CBDT table, = 0.
- `fn major_version_byte_range(self: &Self) -> Range<usize>`
- `fn minor_version_byte_range(self: &Self) -> Range<usize>`
- `fn data(self: &Self, location: &BitmapLocation) -> Result<BitmapData<'a>, ReadError>`

**Traits:** TopLevelTable

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Default**
  - `fn default() -> Self`



