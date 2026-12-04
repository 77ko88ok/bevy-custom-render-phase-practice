**read_fonts > tables > meta**

# Module: tables::meta

## Contents

**Structs**

- [`DataMapRecord`](#datamaprecord) - <https://learn.microsoft.com/en-us/typography/opentype/spec/meta#table-formats>
- [`Meta`](#meta) - [`meta`](https://docs.microsoft.com/en-us/typography/opentype/spec/meta)
- [`ScriptLangTag`](#scriptlangtag)

**Enums**

- [`Metadata`](#metadata) - Data stored in the 'meta' table.

**Constants**

- [`DLNG`](#dlng)
- [`SLNG`](#slng)

---

## read_fonts::tables::meta::DLNG

*Constant*: `Tag`



## read_fonts::tables::meta::DataMapRecord

*Struct*

<https://learn.microsoft.com/en-us/typography/opentype/spec/meta#table-formats>

**Fields:**
- `tag: BigEndian<Tag>` - A tag indicating the type of metadata.
- `data_offset: BigEndian<Offset32>` - Offset in bytes from the beginning of the metadata table to the data for this tag.
- `data_length: BigEndian<u32>` - Length of the data, in bytes. The data is not required to be padded to any byte boundary.

**Methods:**

- `fn tag(self: &Self) -> Tag` - A tag indicating the type of metadata.
- `fn data_offset(self: &Self) -> Offset32` - Offset in bytes from the beginning of the metadata table to the data for this tag.
- `fn data<'a>(self: &Self, data: FontData<'a>) -> Result<Metadata<'a>, ReadError>` - Offset in bytes from the beginning of the metadata table to the data for this tag.
- `fn data_length(self: &Self) -> u32` - Length of the data, in bytes. The data is not required to be padded to any byte boundary.

**Traits:** Zeroable, AnyBitPattern, FixedSize, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::meta::Meta

*Struct*

[`meta`](https://docs.microsoft.com/en-us/typography/opentype/spec/meta)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> u32` - Version number of the metadata table — set to 1.
- `fn flags(self: &Self) -> u32` - Flags — currently unused; set to 0.
- `fn data_maps_count(self: &Self) -> u32` - The number of data maps in the table.
- `fn data_maps(self: &Self) -> &'a [DataMapRecord]` - Array of data map records.
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn flags_byte_range(self: &Self) -> Range<usize>`
- `fn reserved_byte_range(self: &Self) -> Range<usize>`
- `fn data_maps_count_byte_range(self: &Self) -> Range<usize>`
- `fn data_maps_byte_range(self: &Self) -> Range<usize>`

**Traits:** TopLevelTable

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::meta::Metadata

*Enum*

Data stored in the 'meta' table.

**Generic Parameters:**
- 'a

**Variants:**
- `ScriptLangTags(VarLenArray<'a, ScriptLangTag<'a>>)` - Used for the 'dlng' and 'slng' metadata
- `Other(&'a [u8])` - Other metadata, which may exist in certain apple fonts

**Traits:** ReadArgs

**Trait Implementations:**

- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &<Self as >::Args) -> Result<Self, ReadError>`



## read_fonts::tables::meta::SLNG

*Constant*: `Tag`



## read_fonts::tables::meta::ScriptLangTag

*Struct*

**Generic Parameters:**
- 'a

**Tuple Struct**: `()`

**Methods:**

- `fn as_str(self: &Self) -> &'a str`

**Traits:** VarSize

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **AsRef**
  - `fn as_ref(self: &Self) -> &str`



