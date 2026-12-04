**read_fonts > tables > variations**

# Module: tables::variations

## Contents

**Structs**

- [`DeltaRunIter`](#deltaruniter) - Implements the logic for iterating over the individual runs
- [`DeltaSetIndex`](#deltasetindex) - Outer and inner indices for reading from an [ItemVariationStore].
- [`DeltaSetIndexMapFormat0`](#deltasetindexmapformat0) - The [DeltaSetIndexMap](https://learn.microsoft.com/en-us/typography/opentype/spec/otvarcommonformats#associating-target-items-to-variation-data) table format 0
- [`DeltaSetIndexMapFormat1`](#deltasetindexmapformat1) - The [DeltaSetIndexMap](https://learn.microsoft.com/en-us/typography/opentype/spec/otvarcommonformats#associating-target-items-to-variation-data) table format 1
- [`EntryFormat`](#entryformat) - Entry format for a [DeltaSetIndexMap].
- [`FloatItemDelta`](#floatitemdelta) - Floating point item delta computed by an item variation store.
- [`ItemVariationData`](#itemvariationdata) - The [ItemVariationData](https://learn.microsoft.com/en-us/typography/opentype/spec/otvarcommonformats#item-variation-store-header-and-item-variation-data-subtables) subtable
- [`ItemVariationStore`](#itemvariationstore) - The [ItemVariationStore](https://learn.microsoft.com/en-us/typography/opentype/spec/otvarcommonformats#item-variation-store-header-and-item-variation-data-subtables) table
- [`PackedDeltaFetcher`](#packeddeltafetcher) - A decoding helper that adds packed deltas directly to an output slice.
- [`PackedDeltas`](#packeddeltas) - [Packed Deltas](https://learn.microsoft.com/en-us/typography/opentype/spec/otvarcommonformats#packed-deltas)
- [`PackedPointNumbers`](#packedpointnumbers) - [Packed "Point" Numbers](https://learn.microsoft.com/en-us/typography/opentype/spec/otvarcommonformats#packed-point-numbers)
- [`PackedPointNumbersIter`](#packedpointnumbersiter) - An iterator over the packed point numbers data.
- [`RegionAxisCoordinates`](#regionaxiscoordinates) - The [RegionAxisCoordinates](https://learn.microsoft.com/en-us/typography/opentype/spec/otvarcommonformats#variation-regions) record
- [`Tuple`](#tuple) - A [Tuple Record](https://learn.microsoft.com/en-us/typography/opentype/spec/otvarcommonformats#tuple-records)
- [`TupleDeltaIter`](#tupledeltaiter) - An iterator over the deltas for a glyph.
- [`TupleIndex`](#tupleindex)
- [`TupleVariation`](#tuplevariation) - A single set of tuple variation data
- [`TupleVariationCount`](#tuplevariationcount) - The 'tupleVariationCount' field of the [Tuple Variation Store Header][header]
- [`TupleVariationData`](#tuplevariationdata)
- [`TupleVariationHeader`](#tuplevariationheader) - [TupleVariationHeader](https://learn.microsoft.com/en-us/typography/opentype/spec/otvarcommonformats#tuplevariationheader)
- [`TupleVariationHeaderIter`](#tuplevariationheaderiter) - A helper type for iterating over [`TupleVariationHeader`]s.
- [`TupleVariationIter`](#tuplevariationiter) - An iterator over the [`TupleVariation`]s for a specific glyph.
- [`VariationRegion`](#variationregion) - The [VariationRegion](https://learn.microsoft.com/en-us/typography/opentype/spec/otvarcommonformats#variation-regions) record
- [`VariationRegionList`](#variationregionlist) - The [VariationRegionList](https://learn.microsoft.com/en-us/typography/opentype/spec/otvarcommonformats#variation-regions) table

**Enums**

- [`DeltaRunType`](#deltaruntype) - The type of values for a given delta run (influences the number of bytes per delta)
- [`DeltaSetIndexMap`](#deltasetindexmap) - The [DeltaSetIndexMap](https://learn.microsoft.com/en-us/typography/opentype/spec/otvarcommonformats#associating-target-items-to-variation-data) table

**Traits**

- [`FloatItemDeltaTarget`](#floatitemdeltatarget) - Trait for applying floating point item deltas to target values.
- [`TupleDelta`](#tupledelta) - Trait for deltas that are computed in a tuple variation store.

**Constants**

- [`NO_VARIATION_INDEX`](#no_variation_index)

---

## read_fonts::tables::variations::DeltaRunIter

*Struct*

Implements the logic for iterating over the individual runs

**Generic Parameters:**
- 'a

**Methods:**

- `fn skip_fast(self: Self, n: usize) -> Self` - Skips `n` deltas without reading the actual delta values.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## read_fonts::tables::variations::DeltaRunType

*Enum*

The type of values for a given delta run (influences the number of bytes per delta)

The variants are intentionally set to the byte size of the type to allow usage
as a multiplier when computing offsets.

**Variants:**
- `Zero`
- `I8`
- `I16`
- `I32`

**Methods:**

- `fn new(control: u8) -> Self` - The run type for a given control byte

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## read_fonts::tables::variations::DeltaSetIndex

*Struct*

Outer and inner indices for reading from an [ItemVariationStore].

**Fields:**
- `outer: u16` - Outer delta set index.
- `inner: u16` - Inner delta set index.

**Methods:**


**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **From**
  - `fn from(src: VariationIndex) -> DeltaSetIndex`



## read_fonts::tables::variations::DeltaSetIndexMap

*Enum*

The [DeltaSetIndexMap](https://learn.microsoft.com/en-us/typography/opentype/spec/otvarcommonformats#associating-target-items-to-variation-data) table

**Generic Parameters:**
- 'a

**Variants:**
- `Format0(DeltaSetIndexMapFormat0<'a>)`
- `Format1(DeltaSetIndexMapFormat1<'a>)`

**Methods:**

- `fn get(self: &Self, index: u32) -> Result<DeltaSetIndex, ReadError>` - Returns the delta set index for the specified value.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return the `FontData` used to resolve offsets for this table.
- `fn format(self: &Self) -> u8` - DeltaSetIndexMap format: set to 0.
- `fn entry_format(self: &Self) -> EntryFormat` - A packed field that describes the compressed representation of
- `fn map_data(self: &Self) -> &'a [u8]` - The delta-set index mapping data. See details below.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::variations::DeltaSetIndexMapFormat0

*Struct*

The [DeltaSetIndexMap](https://learn.microsoft.com/en-us/typography/opentype/spec/otvarcommonformats#associating-target-items-to-variation-data) table format 0

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - DeltaSetIndexMap format: set to 0.
- `fn entry_format(self: &Self) -> EntryFormat` - A packed field that describes the compressed representation of
- `fn map_count(self: &Self) -> u16` - The number of mapping entries.
- `fn map_data(self: &Self) -> &'a [u8]` - The delta-set index mapping data. See details below.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn entry_format_byte_range(self: &Self) -> Range<usize>`
- `fn map_count_byte_range(self: &Self) -> Range<usize>`
- `fn map_data_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::variations::DeltaSetIndexMapFormat1

*Struct*

The [DeltaSetIndexMap](https://learn.microsoft.com/en-us/typography/opentype/spec/otvarcommonformats#associating-target-items-to-variation-data) table format 1

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - DeltaSetIndexMap format: set to 1.
- `fn entry_format(self: &Self) -> EntryFormat` - A packed field that describes the compressed representation of
- `fn map_count(self: &Self) -> u32` - The number of mapping entries.
- `fn map_data(self: &Self) -> &'a [u8]` - The delta-set index mapping data. See details below.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn entry_format_byte_range(self: &Self) -> Range<usize>`
- `fn map_count_byte_range(self: &Self) -> Range<usize>`
- `fn map_data_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::variations::EntryFormat

*Struct*

Entry format for a [DeltaSetIndexMap].

**Methods:**

- `fn empty() -> Self` - Returns an empty set of flags.
- `fn all() -> Self` - Returns the set containing all flags.
- `fn bits(self: &Self) -> u8` - Returns the raw value of the flags currently stored.
- `fn from_bits(bits: u8) -> Option<Self>` - Convert from underlying bit representation, unless that
- `fn from_bits_truncate(bits: u8) -> Self` - Convert from underlying bit representation, dropping any bits
- `fn is_empty(self: &Self) -> bool` - Returns `true` if no flags are currently stored.
- `fn intersects(self: &Self, other: Self) -> bool` - Returns `true` if there are flags common to both `self` and `other`.
- `fn contains(self: &Self, other: Self) -> bool` - Returns `true` if all of the flags in `other` are contained within `self`.
- `fn insert(self: & mut Self, other: Self)` - Inserts the specified flags in-place.
- `fn remove(self: & mut Self, other: Self)` - Removes the specified flags in-place.
- `fn toggle(self: & mut Self, other: Self)` - Toggles the specified flags in-place.
- `fn intersection(self: Self, other: Self) -> Self` - Returns the intersection between the flags in `self` and
- `fn union(self: Self, other: Self) -> Self` - Returns the union of between the flags in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - Returns the difference between the flags in `self` and `other`.
- `fn entry_size(self: Self) -> u8`
- `fn bit_count(self: Self) -> u8`

**Traits:** AnyBitPattern, Copy, Eq, Zeroable

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - Adds the set of flags.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - Returns the left flags, but with all the right flags toggled.
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - Disables all flags enabled in the set.
- **Not**
  - `fn not(self: Self) -> Self` - Returns the complement of this set of flags.
- **Octal**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - Toggles the set of flags.
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - Returns the intersection between the two sets of flags.
- **Debug**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Scalar**
  - `fn to_raw(self: Self) -> <Self as >::Raw`
  - `fn from_raw(raw: <Self as >::Raw) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **BitOr**
  - `fn bitor(self: Self, other: EntryFormat) -> Self` - Returns the union of the two sets of flags.
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - Disables all flags disabled in the set.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - Returns the set difference of the two sets of flags.
- **Binary**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`



## read_fonts::tables::variations::FloatItemDelta

*Struct*

Floating point item delta computed by an item variation store.

These can be applied to types that implement [`FloatItemDeltaTarget`].

**Tuple Struct**: `()`

**Methods:**

- `fn to_f64(self: Self) -> f64` - Returns the (unrounded) delta value as a 64-bit float.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## read_fonts::tables::variations::FloatItemDeltaTarget

*Trait*

Trait for applying floating point item deltas to target values.

**Methods:**

- `apply_float_delta`



## read_fonts::tables::variations::ItemVariationData

*Struct*

The [ItemVariationData](https://learn.microsoft.com/en-us/typography/opentype/spec/otvarcommonformats#item-variation-store-header-and-item-variation-data-subtables) subtable

**Generic Parameters:**
- 'a

**Methods:**

- `fn delta_set(self: &Self, inner_index: u16) -> impl Trait` - Returns an iterator over the per-region delta values for the specified
- `fn get_delta_row_len(self: &Self) -> usize`
- `fn delta_row_len(word_delta_count: u16, region_index_count: u16) -> usize` - the length of one delta set
- `fn delta_sets_len(item_count: u16, word_delta_count: u16, region_index_count: u16) -> usize`
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn item_count(self: &Self) -> u16` - The number of delta sets for distinct items.
- `fn word_delta_count(self: &Self) -> u16` - A packed field: the high bit is a flag—see details below.
- `fn region_index_count(self: &Self) -> u16` - The number of variation regions referenced.
- `fn region_indexes(self: &Self) -> &'a [BigEndian<u16>]` - Array of indices into the variation region list for the regions
- `fn delta_sets(self: &Self) -> &'a [u8]` - Delta-set rows.
- `fn item_count_byte_range(self: &Self) -> Range<usize>`
- `fn word_delta_count_byte_range(self: &Self) -> Range<usize>`
- `fn region_index_count_byte_range(self: &Self) -> Range<usize>`
- `fn region_indexes_byte_range(self: &Self) -> Range<usize>`
- `fn delta_sets_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::variations::ItemVariationStore

*Struct*

The [ItemVariationStore](https://learn.microsoft.com/en-us/typography/opentype/spec/otvarcommonformats#item-variation-store-header-and-item-variation-data-subtables) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Format— set to 1
- `fn variation_region_list_offset(self: &Self) -> Offset32` - Offset in bytes from the start of the item variation store to
- `fn variation_region_list(self: &Self) -> Result<VariationRegionList<'a>, ReadError>` - Attempt to resolve [`variation_region_list_offset`][Self::variation_region_list_offset].
- `fn item_variation_data_count(self: &Self) -> u16` - The number of item variation data subtables.
- `fn item_variation_data_offsets(self: &Self) -> &'a [BigEndian<Nullable<Offset32>>]` - Offsets in bytes from the start of the item variation store to
- `fn item_variation_data(self: &Self) -> ArrayOfNullableOffsets<'a, ItemVariationData<'a>, Offset32>` - A dynamically resolving wrapper for [`item_variation_data_offsets`][Self::item_variation_data_offsets].
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn variation_region_list_offset_byte_range(self: &Self) -> Range<usize>`
- `fn item_variation_data_count_byte_range(self: &Self) -> Range<usize>`
- `fn item_variation_data_offsets_byte_range(self: &Self) -> Range<usize>`
- `fn compute_delta(self: &Self, index: DeltaSetIndex, coords: &[F2Dot14]) -> Result<i32, ReadError>` - Computes the delta value for the specified index and set of normalized
- `fn compute_float_delta(self: &Self, index: DeltaSetIndex, coords: &[F2Dot14]) -> Result<FloatItemDelta, ReadError>` - Computes the delta value in floating point for the specified index and set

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



## read_fonts::tables::variations::NO_VARIATION_INDEX

*Constant*: `u32`



## read_fonts::tables::variations::PackedDeltaFetcher

*Struct*

A decoding helper that adds packed deltas directly to an output slice.

**Generic Parameters:**
- 'a

**Methods:**

- `fn skip(self: & mut Self, n: usize) -> Result<(), ReadError>`
- `fn add_to_f32_scaled(self: & mut Self, out: & mut [f32], scale: f32) -> Result<(), ReadError>`



## read_fonts::tables::variations::PackedDeltas

*Struct*

[Packed Deltas](https://learn.microsoft.com/en-us/typography/opentype/spec/otvarcommonformats#packed-deltas)

**Generic Parameters:**
- 'a

**Methods:**

- `fn count(self: &Self) -> Option<usize>`
- `fn count_or_compute(self: &Self) -> usize`
- `fn iter(self: &Self) -> DeltaRunIter<'a>`
- `fn fetcher(self: &Self) -> PackedDeltaFetcher<'a>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## read_fonts::tables::variations::PackedPointNumbers

*Struct*

[Packed "Point" Numbers](https://learn.microsoft.com/en-us/typography/opentype/spec/otvarcommonformats#packed-point-numbers)

**Generic Parameters:**
- 'a

**Methods:**

- `fn split_off_front(data: FontData<'a>) -> (Self, FontData<'a>)` - read point numbers off the front of this data, returning the remaining data
- `fn count(self: &Self) -> u16` - The number of points in this set
- `fn iter(self: &Self) -> PackedPointNumbersIter<'a>` - Iterate over the packed points

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::variations::PackedPointNumbersIter

*Struct*

An iterator over the packed point numbers data.

**Generic Parameters:**
- 'a

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## read_fonts::tables::variations::RegionAxisCoordinates

*Struct*

The [RegionAxisCoordinates](https://learn.microsoft.com/en-us/typography/opentype/spec/otvarcommonformats#variation-regions) record

**Fields:**
- `start_coord: BigEndian<F2Dot14>` - The region start coordinate value for the current axis.
- `peak_coord: BigEndian<F2Dot14>` - The region peak coordinate value for the current axis.
- `end_coord: BigEndian<F2Dot14>` - The region end coordinate value for the current axis.

**Methods:**

- `fn start_coord(self: &Self) -> F2Dot14` - The region start coordinate value for the current axis.
- `fn peak_coord(self: &Self) -> F2Dot14` - The region peak coordinate value for the current axis.
- `fn end_coord(self: &Self) -> F2Dot14` - The region end coordinate value for the current axis.

**Traits:** Eq, Zeroable, AnyBitPattern, FixedSize, Copy

**Trait Implementations:**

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
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## read_fonts::tables::variations::Tuple

*Struct*

A [Tuple Record](https://learn.microsoft.com/en-us/typography/opentype/spec/otvarcommonformats#tuple-records)

The tuple variation store formats reference regions within the font’s
variation space using tuple records. A tuple record identifies a position
in terms of normalized coordinates, which use F2DOT14 values.

**Generic Parameters:**
- 'a

**Fields:**
- `values: &'a [BigEndian<F2Dot14>]` - Coordinate array specifying a position within the font’s variation space.

**Methods:**

- `fn values(self: &Self) -> &'a [BigEndian<F2Dot14>]` - Coordinate array specifying a position within the font’s variation space.
- `fn len(self: &Self) -> usize`
- `fn is_empty(self: &Self) -> bool`
- `fn get(self: &Self, idx: usize) -> Option<F2Dot14>`
- `fn read(data: FontData<'a>, axis_count: u16) -> Result<Self, ReadError>` - A constructor that requires additional arguments.

**Traits:** Eq, ReadArgs

**Trait Implementations:**

- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &u16) -> Result<Self, ReadError>`
- **ComputeSize**
  - `fn compute_size(args: &u16) -> Result<usize, ReadError>`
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
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::variations::TupleDelta

*Trait*

Trait for deltas that are computed in a tuple variation store.

**Methods:**

- `is_point`: Returns true if the delta is a point and requires reading two values
- `new`: Creates a new delta for the given position and coordinates. If



## read_fonts::tables::variations::TupleDeltaIter

*Struct*

An iterator over the deltas for a glyph.

**Generic Parameters:**
- 'a
- T

**Fields:**
- `cur: usize`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## read_fonts::tables::variations::TupleIndex

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn bits(self: Self) -> u16`
- `fn from_bits(bits: u16) -> Self`
- `fn embedded_peak_tuple(self: Self) -> bool` - `true` if the header includes an embedded peak tuple.
- `fn intermediate_region(self: Self) -> bool` - `true` if the header includes the two intermediate region tuple records.
- `fn private_point_numbers(self: Self) -> bool` - `true` if the data for this table includes packed point number data.
- `fn tuple_records_index(self: Self) -> Option<u16>`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Scalar**
  - `fn to_raw(self: Self) -> <Self as >::Raw`
  - `fn from_raw(raw: <Self as >::Raw) -> Self`



## read_fonts::tables::variations::TupleVariation

*Struct*

A single set of tuple variation data

**Generic Parameters:**
- 'a
- T

**Methods:**

- `fn has_deltas_for_all_points(self: &Self) -> bool` - Returns true if this tuple provides deltas for all points in a glyph.
- `fn point_numbers(self: &Self) -> PackedPointNumbersIter<'a>`
- `fn peak(self: &Self) -> Tuple<'a>` - Returns the 'peak' tuple for this variation
- `fn intermediate_start(self: &Self) -> Option<Tuple<'a>>`
- `fn intermediate_end(self: &Self) -> Option<Tuple<'a>>`
- `fn compute_scalar(self: &Self, coords: &[F2Dot14]) -> Option<Fixed>` - Compute the fixed point scalar for this tuple at the given location in
- `fn compute_scalar_f32(self: &Self, coords: &[F2Dot14]) -> Option<f32>` - Compute the floating point scalar for this tuple at the given location
- `fn deltas(self: &Self) -> TupleDeltaIter<'a, T>` - Iterate over the deltas for this tuple.
- `fn accumulate_dense_deltas<D>(self: &Self, deltas: & mut [Point<D>], scalar: Fixed) -> Result<(), ReadError>` - Reads the set of deltas from this tuple variation.
- `fn accumulate_sparse_deltas<D>(self: &Self, deltas: & mut [Point<D>], flags: & mut [PointFlags], scalar: Fixed) -> Result<(), ReadError>` - Reads the set of deltas from this tuple variation.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::variations::TupleVariationCount

*Struct*

The 'tupleVariationCount' field of the [Tuple Variation Store Header][header]

The high 4 bits are flags, and the low 12 bits are the number of tuple
variation tables for this glyph. The count can be any number between 1 and 4095.

[header]: https://learn.microsoft.com/en-us/typography/opentype/spec/otvarcommonformats#tuple-variation-store-header

**Tuple Struct**: `()`

**Methods:**

- `fn bits(self: Self) -> u16`
- `fn from_bits(bits: u16) -> Self`
- `fn shared_point_numbers(self: Self) -> bool` - `true` if any tables reference a shared set of point numbers
- `fn count(self: Self) -> u16`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Scalar**
  - `fn to_raw(self: Self) -> <Self as >::Raw`
  - `fn from_raw(raw: <Self as >::Raw) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## read_fonts::tables::variations::TupleVariationData

*Struct*

**Generic Parameters:**
- 'a
- T

**Methods:**

- `fn tuples(self: &Self) -> TupleVariationIter<'a, T>`
- `fn active_tuples_at(self: &Self, coords: &'a [F2Dot14]) -> impl Trait` - Returns an iterator over all of the pairs of (variation tuple, scalar)

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::variations::TupleVariationHeader

*Struct*

[TupleVariationHeader](https://learn.microsoft.com/en-us/typography/opentype/spec/otvarcommonformats#tuplevariationheader)

**Generic Parameters:**
- 'a

**Methods:**

- `fn read(data: FontData<'a>, axis_count: u16) -> Result<Self, ReadError>` - A constructor that requires additional arguments.
- `fn peak_tuple(self: &Self) -> Option<Tuple<'a>>` - Peak tuple record for this tuple variation table — optional,
- `fn intermediate_start_tuple(self: &Self) -> Option<Tuple<'a>>` - Intermediate start tuple record for this tuple variation table
- `fn intermediate_end_tuple(self: &Self) -> Option<Tuple<'a>>` - Intermediate end tuple record for this tuple variation table
- `fn intermediate_tuples(self: &Self) -> Option<(Tuple<'a>, Tuple<'a>)>` - Intermediate tuple records for this tuple variation table
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn variation_data_size(self: &Self) -> u16` - The size in bytes of the serialized data for this tuple
- `fn tuple_index(self: &Self) -> TupleIndex` - A packed field. The high 4 bits are flags (see below). The low
- `fn variation_data_size_byte_range(self: &Self) -> Range<usize>`
- `fn tuple_index_byte_range(self: &Self) -> Range<usize>`
- `fn peak_tuple_byte_range(self: &Self) -> Range<usize>`
- `fn intermediate_start_tuple_byte_range(self: &Self) -> Range<usize>`
- `fn intermediate_end_tuple_byte_range(self: &Self) -> Range<usize>`

**Traits:** ReadArgs

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &u16) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::variations::TupleVariationHeaderIter

*Struct*

A helper type for iterating over [`TupleVariationHeader`]s.

**Generic Parameters:**
- 'a

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## read_fonts::tables::variations::TupleVariationIter

*Struct*

An iterator over the [`TupleVariation`]s for a specific glyph.

**Generic Parameters:**
- 'a
- T

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## read_fonts::tables::variations::VariationRegion

*Struct*

The [VariationRegion](https://learn.microsoft.com/en-us/typography/opentype/spec/otvarcommonformats#variation-regions) record

**Generic Parameters:**
- 'a

**Fields:**
- `region_axes: &'a [RegionAxisCoordinates]` - Array of region axis coordinates records, in the order of axes

**Methods:**

- `fn region_axes(self: &Self) -> &'a [RegionAxisCoordinates]` - Array of region axis coordinates records, in the order of axes
- `fn read(data: FontData<'a>, axis_count: u16) -> Result<Self, ReadError>` - A constructor that requires additional arguments.
- `fn compute_scalar(self: &Self, coords: &[F2Dot14]) -> Fixed` - Computes a scalar value for this region and the specified
- `fn compute_scalar_f32(self: &Self, coords: &[F2Dot14]) -> f32` - Computes a floating point scalar value for this region and the

**Traits:** Eq, ReadArgs

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &u16) -> Result<Self, ReadError>`
- **ComputeSize**
  - `fn compute_size(args: &u16) -> Result<usize, ReadError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## read_fonts::tables::variations::VariationRegionList

*Struct*

The [VariationRegionList](https://learn.microsoft.com/en-us/typography/opentype/spec/otvarcommonformats#variation-regions) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn axis_count(self: &Self) -> u16` - The number of variation axes for this font. This must be the
- `fn region_count(self: &Self) -> u16` - The number of variation region tables in the variation region
- `fn variation_regions(self: &Self) -> ComputedArray<'a, VariationRegion<'a>>` - Array of variation regions.
- `fn axis_count_byte_range(self: &Self) -> Range<usize>`
- `fn region_count_byte_range(self: &Self) -> Range<usize>`
- `fn variation_regions_byte_range(self: &Self) -> Range<usize>`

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



