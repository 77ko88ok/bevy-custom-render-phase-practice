**read_fonts > tables > varc**

# Module: tables::varc

## Contents

**Structs**

- [`ConditionList`](#conditionlist)
- [`DecomposedTransform`](#decomposedtransform) - <https://github.com/fonttools/fonttools/blob/5e6b12d12fa08abafbeb7570f47707fbedf69a45/Lib/fontTools/misc/transform.py#L410>
- [`MultiItemVariationData`](#multiitemvariationdata)
- [`MultiItemVariationStore`](#multiitemvariationstore) - * <https://github.com/fonttools/fonttools/blob/5e6b12d12fa08abafbeb7570f47707fbedf69a45/Lib/fontTools/ttLib/tables/otData.py#L3451-L3457>
- [`SparseRegionAxisCoordinates`](#sparseregionaxiscoordinates)
- [`SparseVariationRegion`](#sparsevariationregion)
- [`SparseVariationRegionList`](#sparsevariationregionlist)
- [`Varc`](#varc) - [VARC](https://github.com/harfbuzz/boring-expansion-spec/blob/main/VARC.md) (Variable Composites / Components Table)
- [`VarcComponent`](#varccomponent)
- [`VarcFlags`](#varcflags) - Flags used in the [VarcComponent] byte stream
- [`VarcGlyph`](#varcglyph) - A VARC glyph doesn't have any root level attributes, it's just a list of components

---

## read_fonts::tables::varc::ConditionList

*Struct*

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn condition_count(self: &Self) -> u32`
- `fn condition_offsets(self: &Self) -> &'a [BigEndian<Offset32>]`
- `fn conditions(self: &Self) -> ArrayOfOffsets<'a, Condition<'a>, Offset32>` - A dynamically resolving wrapper for [`condition_offsets`][Self::condition_offsets].
- `fn condition_count_byte_range(self: &Self) -> Range<usize>`
- `fn condition_offsets_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::varc::DecomposedTransform

*Struct*

<https://github.com/fonttools/fonttools/blob/5e6b12d12fa08abafbeb7570f47707fbedf69a45/Lib/fontTools/misc/transform.py#L410>

**Methods:**

- `fn translate_x(self: &Self) -> f32`
- `fn translate_y(self: &Self) -> f32`
- `fn rotation(self: &Self) -> f32`
- `fn scale_x(self: &Self) -> f32`
- `fn scale_y(self: &Self) -> f32`
- `fn skew_x(self: &Self) -> f32`
- `fn skew_y(self: &Self) -> f32`
- `fn center_x(self: &Self) -> f32`
- `fn center_y(self: &Self) -> f32`
- `fn set_translate_x(self: & mut Self, value: f32)`
- `fn set_translate_y(self: & mut Self, value: f32)`
- `fn set_rotation(self: & mut Self, value: f32)`
- `fn set_scale_x(self: & mut Self, value: f32)`
- `fn set_scale_y(self: & mut Self, value: f32)`
- `fn set_skew_x(self: & mut Self, value: f32)`
- `fn set_skew_y(self: & mut Self, value: f32)`
- `fn set_center_x(self: & mut Self, value: f32)`
- `fn set_center_y(self: & mut Self, value: f32)`
- `fn matrix(self: &Self) -> Matrix<f32>` - Convert decomposed form to 2x3 matrix form.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::varc::MultiItemVariationData

*Struct*

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8`
- `fn region_index_count(self: &Self) -> u16`
- `fn region_indices(self: &Self) -> &'a [BigEndian<u16>]`
- `fn raw_delta_sets(self: &Self) -> &'a [u8]`
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn region_index_count_byte_range(self: &Self) -> Range<usize>`
- `fn region_indices_byte_range(self: &Self) -> Range<usize>`
- `fn raw_delta_sets_byte_range(self: &Self) -> Range<usize>`
- `fn delta_sets(self: &Self) -> Result<Index2<'a>, ReadError>` - An [Index2] where each item is a [PackedDeltas]
- `fn delta_set(self: &Self, i: usize) -> Result<PackedDeltas<'a>, ReadError>` - Read a specific delta set.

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



## read_fonts::tables::varc::MultiItemVariationStore

*Struct*

* <https://github.com/fonttools/fonttools/blob/5e6b12d12fa08abafbeb7570f47707fbedf69a45/Lib/fontTools/ttLib/tables/otData.py#L3451-L3457>
* <https://github.com/harfbuzz/harfbuzz/blob/7be12b33e3f07067c159d8f516eb31df58c75876/src/hb-ot-layout-common.hh#L3517-L3520C3>

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16`
- `fn region_list_offset(self: &Self) -> Offset32`
- `fn region_list(self: &Self) -> Result<SparseVariationRegionList<'a>, ReadError>` - Attempt to resolve [`region_list_offset`][Self::region_list_offset].
- `fn variation_data_count(self: &Self) -> u16`
- `fn variation_data_offsets(self: &Self) -> &'a [BigEndian<Offset32>]`
- `fn variation_data(self: &Self) -> ArrayOfOffsets<'a, MultiItemVariationData<'a>, Offset32>` - A dynamically resolving wrapper for [`variation_data_offsets`][Self::variation_data_offsets].
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn region_list_offset_byte_range(self: &Self) -> Range<usize>`
- `fn variation_data_count_byte_range(self: &Self) -> Range<usize>`
- `fn variation_data_offsets_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::varc::SparseRegionAxisCoordinates

*Struct*

**Fields:**
- `axis_index: BigEndian<u16>`
- `start: BigEndian<crate::types::F2Dot14>`
- `peak: BigEndian<crate::types::F2Dot14>`
- `end: BigEndian<crate::types::F2Dot14>`

**Methods:**

- `fn axis_index(self: &Self) -> u16`
- `fn start(self: &Self) -> F2Dot14`
- `fn peak(self: &Self) -> F2Dot14`
- `fn end(self: &Self) -> F2Dot14`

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



## read_fonts::tables::varc::SparseVariationRegion

*Struct*

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn region_axis_count(self: &Self) -> u16`
- `fn region_axes(self: &Self) -> &'a [SparseRegionAxisCoordinates]`
- `fn region_axis_count_byte_range(self: &Self) -> Range<usize>`
- `fn region_axes_byte_range(self: &Self) -> Range<usize>`
- `fn compute_scalar_f32(self: &Self, coords: &[F2Dot14]) -> f32` - Computes a floating point scalar value for this sparse region and the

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



## read_fonts::tables::varc::SparseVariationRegionList

*Struct*

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn region_count(self: &Self) -> u16`
- `fn region_offsets(self: &Self) -> &'a [BigEndian<Offset32>]`
- `fn regions(self: &Self) -> ArrayOfOffsets<'a, SparseVariationRegion<'a>, Offset32>` - A dynamically resolving wrapper for [`region_offsets`][Self::region_offsets].
- `fn region_count_byte_range(self: &Self) -> Range<usize>`
- `fn region_offsets_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::varc::Varc

*Struct*

[VARC](https://github.com/harfbuzz/boring-expansion-spec/blob/main/VARC.md) (Variable Composites / Components Table)

[FontTools VARC](https://github.com/fonttools/fonttools/blob/5e6b12d12fa08abafbeb7570f47707fbedf69a45/Lib/fontTools/ttLib/tables/otData.py#L3459-L3476)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> MajorMinor` - Major/minor version number. Set to 1.0.
- `fn coverage_offset(self: &Self) -> Offset32`
- `fn coverage(self: &Self) -> Result<CoverageTable<'a>, ReadError>` - Attempt to resolve [`coverage_offset`][Self::coverage_offset].
- `fn multi_var_store_offset(self: &Self) -> Nullable<Offset32>`
- `fn multi_var_store(self: &Self) -> Option<Result<MultiItemVariationStore<'a>, ReadError>>` - Attempt to resolve [`multi_var_store_offset`][Self::multi_var_store_offset].
- `fn condition_list_offset(self: &Self) -> Nullable<Offset32>`
- `fn condition_list(self: &Self) -> Option<Result<ConditionList<'a>, ReadError>>` - Attempt to resolve [`condition_list_offset`][Self::condition_list_offset].
- `fn axis_indices_list_offset(self: &Self) -> Nullable<Offset32>`
- `fn axis_indices_list(self: &Self) -> Option<Result<Index2<'a>, ReadError>>` - Attempt to resolve [`axis_indices_list_offset`][Self::axis_indices_list_offset].
- `fn var_composite_glyphs_offset(self: &Self) -> Offset32`
- `fn var_composite_glyphs(self: &Self) -> Result<Index2<'a>, ReadError>` - Attempt to resolve [`var_composite_glyphs_offset`][Self::var_composite_glyphs_offset].
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn coverage_offset_byte_range(self: &Self) -> Range<usize>`
- `fn multi_var_store_offset_byte_range(self: &Self) -> Range<usize>`
- `fn condition_list_offset_byte_range(self: &Self) -> Range<usize>`
- `fn axis_indices_list_offset_byte_range(self: &Self) -> Range<usize>`
- `fn var_composite_glyphs_offset_byte_range(self: &Self) -> Range<usize>`
- `fn axis_indices(self: &Self, nth: usize) -> Result<PackedDeltas, ReadError>` - Friendlier accessor than directly using raw data via [Index2]
- `fn glyph(self: &Self, nth: usize) -> Result<VarcGlyph, ReadError>` - Friendlier accessor than directly using raw data via [Index2]

**Traits:** TopLevelTable

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::varc::VarcComponent

*Struct*

**Generic Parameters:**
- 'a

**Methods:**

- `fn flags(self: &Self) -> VarcFlags`
- `fn gid(self: &Self) -> GlyphId`
- `fn condition_index(self: &Self) -> Option<u32>`
- `fn transform(self: &Self) -> &DecomposedTransform`
- `fn axis_indices_index(self: &Self) -> Option<u32>`
- `fn axis_values(self: &Self) -> Option<&PackedDeltas<'a>>`
- `fn axis_values_var_index(self: &Self) -> Option<u32>`
- `fn transform_var_index(self: &Self) -> Option<u32>`



## read_fonts::tables::varc::VarcFlags

*Struct*

Flags used in the [VarcComponent] byte stream

<https://github.com/harfbuzz/boring-expansion-spec/blob/main/VARC.md#variable-component-flags>

**Methods:**

- `fn empty() -> Self` - Returns an empty set of flags.
- `fn all() -> Self` - Returns the set containing all flags.
- `fn bits(self: &Self) -> u32` - Returns the raw value of the flags currently stored.
- `fn from_bits(bits: u32) -> Option<Self>` - Convert from underlying bit representation, unless that
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from underlying bit representation, dropping any bits
- `fn is_empty(self: &Self) -> bool` - Returns `true` if no flags are currently stored.
- `fn intersects(self: &Self, other: Self) -> bool` - Returns `true` if there are flags common to both `self` and `other`.
- `fn contains(self: &Self, other: Self) -> bool` - Returns `true` if all of the flags in `other` are contained within `self`.
- `fn insert(self: & mut Self, other: Self)` - Inserts the specified flags in-place.
- `fn remove(self: & mut Self, other: Self)` - Removes the specified flags in-place.
- `fn toggle(self: & mut Self, other: Self)` - Toggles the specified flags in-place.
- `fn intersection(self: Self, other: Self) -> Self` - Returns the intersection between the flags in `self` and
- `fn union(self: Self, other: Self) -> Self` - Returns the union of between the flags in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - Returns the difference between the flags in `self` and `other`.

**Traits:** AnyBitPattern, Copy, Eq, Zeroable

**Trait Implementations:**

- **Binary**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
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
  - `fn bitor(self: Self, other: VarcFlags) -> Self` - Returns the union of the two sets of flags.
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - Disables all flags disabled in the set.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - Returns the set difference of the two sets of flags.



## read_fonts::tables::varc::VarcGlyph

*Struct*

A VARC glyph doesn't have any root level attributes, it's just a list of components

<https://github.com/harfbuzz/boring-expansion-spec/blob/main/VARC.md#variable-composite-description>

**Generic Parameters:**
- 'a

**Methods:**

- `fn components(self: &Self) -> impl Trait` - <https://github.com/fonttools/fonttools/blob/5e6b12d12fa08abafbeb7570f47707fbedf69a45/Lib/fontTools/ttLib/tables/otTables.py#L404-L409>



