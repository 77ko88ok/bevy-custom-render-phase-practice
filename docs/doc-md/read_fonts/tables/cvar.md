**read_fonts > tables > cvar**

# Module: tables::cvar

## Contents

**Structs**

- [`Cvar`](#cvar) - The [cvar](https://learn.microsoft.com/en-us/typography/opentype/spec/cvar) table.
- [`CvtDelta`](#cvtdelta) - Delta for an entry in the control value table.

**Type Aliases**

- [`CvtVariationData`](#cvtvariationdata) - Variation data specialized for the CVT variation table.

---

## read_fonts::tables::cvar::Cvar

*Struct*

The [cvar](https://learn.microsoft.com/en-us/typography/opentype/spec/cvar) table.

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> MajorMinor` - Major/minor version number of the CVT variations table — set to (1,0).
- `fn tuple_variation_count(self: &Self) -> TupleVariationCount` - A packed field. The high 4 bits are flags, and the low 12 bits
- `fn data_offset(self: &Self) -> Offset16` - Offset from the start of the 'cvar' table to the serialized data.
- `fn data(self: &Self) -> Result<FontData<'a>, ReadError>` - Attempt to resolve [`data_offset`][Self::data_offset].
- `fn tuple_variation_headers(self: &Self) -> VarLenArray<'a, TupleVariationHeader<'a>>` - Array of tuple variation headers.
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn tuple_variation_count_byte_range(self: &Self) -> Range<usize>`
- `fn data_offset_byte_range(self: &Self) -> Range<usize>`
- `fn tuple_variation_headers_byte_range(self: &Self) -> Range<usize>`
- `fn variation_data(self: &Self, axis_count: u16) -> Result<CvtVariationData<'a>, ReadError>` - Returns the variation data containing the tuples and deltas for the
- `fn deltas(self: &Self, axis_count: u16, coords: &[F2Dot14], deltas: & mut [i32]) -> Result<(), ReadError>` - Computes the accumulated deltas for the given set of normalized

**Traits:** TopLevelTable

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::cvar::CvtDelta

*Struct*

Delta for an entry in the control value table.

**Fields:**
- `position: u16` - The index in the CVT.
- `value: i32` - The delta to apply to the value in the CVT.

**Methods:**

- `fn apply_scalar(self: Self, scalar: Fixed) -> Fixed` - Applies a tuple scalar to this delta.

**Traits:** Copy, Eq

**Trait Implementations:**

- **TupleDelta**
  - `fn is_point() -> bool`
  - `fn new(position: u16, x: i32, _y: i32) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## read_fonts::tables::cvar::CvtVariationData

*Type Alias*: `super::variations::TupleVariationData<'a, CvtDelta>`

Variation data specialized for the CVT variation table.



