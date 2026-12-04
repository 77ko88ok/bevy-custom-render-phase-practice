**read_fonts > tables > mvar**

# Module: tables::mvar

## Contents

**Modules**

- [`tags`](#tags) - Four-byte tags used to represent particular metric or other values.

**Structs**

- [`Mvar`](#mvar) - The [MVAR (Metrics Variations)](https://docs.microsoft.com/en-us/typography/opentype/spec/mvar) table
- [`ValueRecord`](#valuerecord) - [ValueRecord](https://learn.microsoft.com/en-us/typography/opentype/spec/mvar#table-formats) metrics variation record

---

## read_fonts::tables::mvar::Mvar

*Struct*

The [MVAR (Metrics Variations)](https://docs.microsoft.com/en-us/typography/opentype/spec/mvar) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> MajorMinor` - Major version number of the horizontal metrics variations table — set to 1.
- `fn value_record_size(self: &Self) -> u16` - The size in bytes of each value record — must be greater than zero.
- `fn value_record_count(self: &Self) -> u16` - The number of value records — may be zero.
- `fn item_variation_store_offset(self: &Self) -> Nullable<Offset16>` - Offset in bytes from the start of this table to the item variation store table. If valueRecordCount is zero, set to zero; if valueRecordCount is greater than zero, must be greater than zero.
- `fn item_variation_store(self: &Self) -> Option<Result<ItemVariationStore<'a>, ReadError>>` - Attempt to resolve [`item_variation_store_offset`][Self::item_variation_store_offset].
- `fn value_records(self: &Self) -> &'a [ValueRecord]` - Array of value records that identify target items and the associated delta-set index for each. The valueTag records must be in binary order of their valueTag field.
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn _reserved_byte_range(self: &Self) -> Range<usize>`
- `fn value_record_size_byte_range(self: &Self) -> Range<usize>`
- `fn value_record_count_byte_range(self: &Self) -> Range<usize>`
- `fn item_variation_store_offset_byte_range(self: &Self) -> Range<usize>`
- `fn value_records_byte_range(self: &Self) -> Range<usize>`
- `fn metric_delta(self: &Self, tag: Tag, coords: &[F2Dot14]) -> Result<Fixed, ReadError>` - Returns the metric delta for the specified tag and normalized

**Traits:** TopLevelTable

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::mvar::ValueRecord

*Struct*

[ValueRecord](https://learn.microsoft.com/en-us/typography/opentype/spec/mvar#table-formats) metrics variation record

**Fields:**
- `value_tag: BigEndian<Tag>` - Four-byte tag identifying a font-wide measure.
- `delta_set_outer_index: BigEndian<u16>` - A delta-set outer index — used to select an item variation data subtable within the item variation store.
- `delta_set_inner_index: BigEndian<u16>` - A delta-set inner index — used to select a delta-set row within an item variation data subtable.

**Methods:**

- `fn value_tag(self: &Self) -> Tag` - Four-byte tag identifying a font-wide measure.
- `fn delta_set_outer_index(self: &Self) -> u16` - A delta-set outer index — used to select an item variation data subtable within the item variation store.
- `fn delta_set_inner_index(self: &Self) -> u16` - A delta-set inner index — used to select a delta-set row within an item variation data subtable.

**Traits:** Copy, Eq, Zeroable, AnyBitPattern, FixedSize

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## Module: tags

Four-byte tags used to represent particular metric or other values.



