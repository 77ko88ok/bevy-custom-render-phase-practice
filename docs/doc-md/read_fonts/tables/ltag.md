**read_fonts > tables > ltag**

# Module: tables::ltag

## Contents

**Structs**

- [`FTStringRange`](#ftstringrange) - Offset and length of string in `ltag` table.
- [`Ltag`](#ltag) - The [language tag](https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6ltag.html) table.

---

## read_fonts::tables::ltag::FTStringRange

*Struct*

Offset and length of string in `ltag` table.

**Fields:**
- `offset: BigEndian<u16>` - Offset from the start of the table to the beginning of the string.
- `length: BigEndian<u16>` - String length (in bytes).

**Methods:**

- `fn offset(self: &Self) -> u16` - Offset from the start of the table to the beginning of the string.
- `fn length(self: &Self) -> u16` - String length (in bytes).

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



## read_fonts::tables::ltag::Ltag

*Struct*

The [language tag](https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6ltag.html) table.

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> u32` - Table version; currently 1.
- `fn flags(self: &Self) -> u32` - Table flags; currently none defined.
- `fn num_tags(self: &Self) -> u32` - Number of language tags which follow.
- `fn tag_ranges(self: &Self) -> &'a [FTStringRange]` - Range of each tag's string.
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn flags_byte_range(self: &Self) -> Range<usize>`
- `fn num_tags_byte_range(self: &Self) -> Range<usize>`
- `fn tag_ranges_byte_range(self: &Self) -> Range<usize>`
- `fn tag_indices(self: &Self) -> impl Trait` - Returns an iterator yielding the index and string value of each
- `fn index_for_tag(self: &Self, tag: &str) -> Option<u32>` - Returns the index of the given language tag.

**Traits:** TopLevelTable

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



