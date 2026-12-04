**read_fonts > tables > hdmx**

# Module: tables::hdmx

## Contents

**Structs**

- [`DeviceRecord`](#devicerecord)
- [`Hdmx`](#hdmx) - The [Horizontal Device Metrics](https://learn.microsoft.com/en-us/typography/opentype/spec/hdmx) table.

---

## read_fonts::tables::hdmx::DeviceRecord

*Struct*

**Generic Parameters:**
- 'a

**Fields:**
- `pixel_size: u8` - Pixel size for following widths (as ppem).
- `max_width: u8` - Maximum width.
- `widths: &'a [u8]` - Array of glyphs (numGlyphs is from the 'maxp' table).

**Methods:**

- `fn pixel_size(self: &Self) -> u8` - Pixel size for following widths (as ppem).
- `fn max_width(self: &Self) -> u8` - Maximum width.
- `fn widths(self: &Self) -> &'a [u8]` - Array of widths, indexed by glyph id.
- `fn read(data: FontData<'a>, num_glyphs: u16, size_device_record: u32) -> Result<Self, ReadError>` - A constructor that requires additional arguments.

**Traits:** Eq, ReadArgs

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &(u16, u32)) -> Result<Self, ReadError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **ComputeSize**
  - `fn compute_size(args: &(u16, u32)) -> Result<usize, ReadError>`



## read_fonts::tables::hdmx::Hdmx

*Struct*

The [Horizontal Device Metrics](https://learn.microsoft.com/en-us/typography/opentype/spec/hdmx) table.

**Generic Parameters:**
- 'a

**Methods:**

- `fn read(data: FontData<'a>, num_glyphs: u16) -> Result<Self, ReadError>` - A constructor that requires additional arguments.
- `fn record_for_size(self: &Self, size: u8) -> Option<DeviceRecord<'a>>` - Returns for the device record that exactly matches the given
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> u16` - Table version number (set to 0).
- `fn num_records(self: &Self) -> u16` - Number of device records.
- `fn size_device_record(self: &Self) -> u32` - Size of device record, 32-bit aligned.
- `fn records(self: &Self) -> ComputedArray<'a, DeviceRecord<'a>>` - Array of device records.
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn num_records_byte_range(self: &Self) -> Range<usize>`
- `fn size_device_record_byte_range(self: &Self) -> Range<usize>`
- `fn records_byte_range(self: &Self) -> Range<usize>`

**Traits:** TopLevelTable, ReadArgs

**Trait Implementations:**

- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &u16) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Default**
  - `fn default() -> Self`



