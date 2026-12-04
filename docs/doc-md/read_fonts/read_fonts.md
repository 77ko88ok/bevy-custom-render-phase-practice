**read_fonts**

# Module: read_fonts

## Contents

**Modules**

- [`array`](#array) - Custom array types
- [`collections`](#collections) - Data structures useful for font work.
- [`model`](#model) - Higher level interface for accessing font data.
- [`ps`](#ps) - PostScript fonts.
- [`tables`](#tables) - The various font tables

**Macros**

- [`basic_table_impls`](#basic_table_impls)

**Structs**

- [`CollectionRef`](#collectionref) - Reference to the content of a font collection file.
- [`FontRef`](#fontref) - Reference to an in-memory font.
- [`TTCHeader`](#ttcheader) - [TTC Header](https://learn.microsoft.com/en-us/typography/opentype/spec/otff#ttc-header)
- [`TableDirectory`](#tabledirectory) - The OpenType [Table Directory](https://docs.microsoft.com/en-us/typography/opentype/spec/otff#table-directory)
- [`TableRecord`](#tablerecord) - Record for a table in a font.

**Enums**

- [`FileRef`](#fileref) - Reference to the content of a font or font collection file.

---

## read_fonts::CollectionRef

*Struct*

Reference to the content of a font collection file.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(data: &'a [u8]) -> Result<Self, ReadError>` - Creates a new reference to a font collection.
- `fn len(self: &Self) -> u32` - Returns the number of fonts in the collection.
- `fn is_empty(self: &Self) -> bool` - Returns true if the collection is empty.
- `fn get(self: &Self, index: u32) -> Result<FontRef<'a>, ReadError>` - Returns the font in the collection at the specified index.
- `fn iter(self: &Self) -> impl Trait` - Returns an iterator over the fonts in the collection.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::FileRef

*Enum*

Reference to the content of a font or font collection file.

**Generic Parameters:**
- 'a

**Variants:**
- `Font(FontRef<'a>)` - A single font.
- `Collection(CollectionRef<'a>)` - A collection of fonts.

**Methods:**

- `fn new(data: &'a [u8]) -> Result<Self, ReadError>` - Creates a new reference to a file representing a font or font collection.
- `fn fonts(self: &Self) -> impl Trait` - Returns an iterator over the fonts contained in the file.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::FontRef

*Struct*

Reference to an in-memory font.

This is a simple implementation of the [`TableProvider`] trait backed
by a borrowed slice containing font data.

**Generic Parameters:**
- 'a

**Fields:**
- `table_directory: TableDirectory<'a>`

**Methods:**

- `fn new(data: &'a [u8]) -> Result<Self, ReadError>` - Creates a new reference to an in-memory font backed by the given data.
- `fn from_index(data: &'a [u8], index: u32) -> Result<Self, ReadError>` - Creates a new reference to an in-memory font at the specified index
- `fn data(self: &Self) -> FontData<'a>` - Returns the underlying font data.
- `fn ttc_index(self: &Self) -> Option<u32>` - If the font is in a TrueType collection (ttc) file, returns the index
- `fn table_directory(self: &Self) -> &TableDirectory<'a>` - Returns the associated table directory.
- `fn table_data(self: &Self, tag: Tag) -> Option<FontData<'a>>` - Returns the data for the table with the specified tag, if present.
- `fn fonts(data: &'a [u8]) -> impl Trait` - Returns an iterator over all of the available fonts in

**Trait Implementations:**

- **TableProvider**
  - `fn data_for_tag(self: &Self, tag: Tag) -> Option<FontData<'a>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::TTCHeader

*Struct*

[TTC Header](https://learn.microsoft.com/en-us/typography/opentype/spec/otff#ttc-header)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn ttc_tag(self: &Self) -> Tag` - Font Collection ID string: \"ttcf\"
- `fn version(self: &Self) -> MajorMinor` - Major/minor version of the TTC Header
- `fn num_fonts(self: &Self) -> u32` - Number of fonts in TTC
- `fn table_directory_offsets(self: &Self) -> &'a [BigEndian<u32>]` - Array of offsets to the TableDirectory for each font from the beginning of the file
- `fn dsig_tag(self: &Self) -> Option<u32>` - Tag indicating that a DSIG table exists, 0x44534947 ('DSIG') (null if no signature)
- `fn dsig_length(self: &Self) -> Option<u32>` - The length (in bytes) of the DSIG table (null if no signature)
- `fn dsig_offset(self: &Self) -> Option<u32>` - The offset (in bytes) of the DSIG table from the beginning of the TTC file (null if no signature)
- `fn ttc_tag_byte_range(self: &Self) -> Range<usize>`
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn num_fonts_byte_range(self: &Self) -> Range<usize>`
- `fn table_directory_offsets_byte_range(self: &Self) -> Range<usize>`
- `fn dsig_tag_byte_range(self: &Self) -> Range<usize>`
- `fn dsig_length_byte_range(self: &Self) -> Range<usize>`
- `fn dsig_offset_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## read_fonts::TableDirectory

*Struct*

The OpenType [Table Directory](https://docs.microsoft.com/en-us/typography/opentype/spec/otff#table-directory)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn sfnt_version(self: &Self) -> u32` - 0x00010000 or 0x4F54544F
- `fn num_tables(self: &Self) -> u16` - Number of tables.
- `fn search_range(self: &Self) -> u16`
- `fn entry_selector(self: &Self) -> u16`
- `fn range_shift(self: &Self) -> u16`
- `fn table_records(self: &Self) -> &'a [TableRecord]` - Table records array—one for each top-level table in the font
- `fn sfnt_version_byte_range(self: &Self) -> Range<usize>`
- `fn num_tables_byte_range(self: &Self) -> Range<usize>`
- `fn search_range_byte_range(self: &Self) -> Range<usize>`
- `fn entry_selector_byte_range(self: &Self) -> Range<usize>`
- `fn range_shift_byte_range(self: &Self) -> Range<usize>`
- `fn table_records_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## read_fonts::TableRecord

*Struct*

Record for a table in a font.

**Fields:**
- `tag: BigEndian<Tag>` - Table identifier.
- `checksum: BigEndian<u32>` - Checksum for the table.
- `offset: BigEndian<u32>` - Offset from the beginning of the font data.
- `length: BigEndian<u32>` - Length of the table.

**Methods:**

- `fn tag(self: &Self) -> Tag` - Table identifier.
- `fn checksum(self: &Self) -> u32` - Checksum for the table.
- `fn offset(self: &Self) -> u32` - Offset from the beginning of the font data.
- `fn length(self: &Self) -> u32` - Length of the table.

**Traits:** AnyBitPattern, FixedSize, Copy, Eq, Zeroable

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## Module: array

Custom array types



## read_fonts::basic_table_impls

*Declarative Macro*

```rust
macro_rules! basic_table_impls {
    (impl_the_methods) => { ... };
}
```



## Module: collections

Data structures useful for font work.



## Module: model

Higher level interface for accessing font data.



## Module: ps

PostScript fonts.



## Module: tables

The various font tables



