**read_fonts > tables > morx**

# Module: tables::morx

## Contents

**Structs**

- [`Chain`](#chain) - A chain in a `morx` table.
- [`ContextualEntryData`](#contextualentrydata) - Entry payload in a contextual subtable state machine.
- [`ContextualSubtable`](#contextualsubtable) - Contextual glyph substitution subtable.
- [`Feature`](#feature) - Used to compute the sub-feature flags for a list of requested features and settings.
- [`InsertionEntryData`](#insertionentrydata) - Entry payload in an insertion subtable state machine.
- [`InsertionSubtable`](#insertionsubtable) - Insertion glyph substitution subtable.
- [`LigatureSubtable`](#ligaturesubtable) - Ligature glyph substitution subtable.
- [`Morx`](#morx) - The [morx (Extended Glyph Metamorphosis)](https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6morx.html) table.
- [`Subtable`](#subtable) - A subtable in a `morx` chain.

**Enums**

- [`SubtableKind`](#subtablekind) - The various `morx` subtable formats.

---

## read_fonts::tables::morx::Chain

*Struct*

A chain in a `morx` table.

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn default_flags(self: &Self) -> u32` - The default specification for subtables.
- `fn chain_length(self: &Self) -> u32` - Total byte count, including this header; must be a multiple of 4.
- `fn n_feature_entries(self: &Self) -> u32` - Number of feature subtable entries.
- `fn n_subtables(self: &Self) -> u32` - The number of subtables in the chain.
- `fn features(self: &Self) -> &'a [Feature]` - Feature entries for this chain.
- `fn subtables(self: &Self) -> VarLenArray<'a, Subtable<'a>>` - Array of chain subtables.
- `fn default_flags_byte_range(self: &Self) -> Range<usize>`
- `fn chain_length_byte_range(self: &Self) -> Range<usize>`
- `fn n_feature_entries_byte_range(self: &Self) -> Range<usize>`
- `fn n_subtables_byte_range(self: &Self) -> Range<usize>`
- `fn features_byte_range(self: &Self) -> Range<usize>`
- `fn subtables_byte_range(self: &Self) -> Range<usize>`

**Traits:** VarSize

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



## read_fonts::tables::morx::ContextualEntryData

*Struct*

Entry payload in a contextual subtable state machine.

**Fields:**
- `mark_index: BigEndian<u16>` - Index of the substitution table for the marked glyph (use 0xFFFF for
- `current_index: BigEndian<u16>` - Index of the substitution table for the current glyph (use 0xFFFF for

**Methods:**

- `fn mark_index(self: &Self) -> u16` - Index of the substitution table for the marked glyph (use 0xFFFF for
- `fn current_index(self: &Self) -> u16` - Index of the substitution table for the current glyph (use 0xFFFF for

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



## read_fonts::tables::morx::ContextualSubtable

*Struct*

Contextual glyph substitution subtable.

**Generic Parameters:**
- 'a

**Fields:**
- `state_table: super::aat::ExtendedStateTable<'a, ContextualEntryData>`
- `lookups: ArrayOfOffsets<'a, super::aat::LookupU16<'a>, Offset32>` - List of lookups specifying substitutions. The index into this array

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::morx::Feature

*Struct*

Used to compute the sub-feature flags for a list of requested features and settings.

**Fields:**
- `feature_type: BigEndian<u16>` - The type of feature.
- `feature_settings: BigEndian<u16>` - The feature's setting (aka selector).
- `enable_flags: BigEndian<u32>` - Flags for the settings that this feature and setting enables.
- `disable_flags: BigEndian<u32>` - Complement of flags for the settings that this feature and setting disable.

**Methods:**

- `fn feature_type(self: &Self) -> u16` - The type of feature.
- `fn feature_settings(self: &Self) -> u16` - The feature's setting (aka selector).
- `fn enable_flags(self: &Self) -> u32` - Flags for the settings that this feature and setting enables.
- `fn disable_flags(self: &Self) -> u32` - Complement of flags for the settings that this feature and setting disable.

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



## read_fonts::tables::morx::InsertionEntryData

*Struct*

Entry payload in an insertion subtable state machine.

**Fields:**
- `current_insert_index: BigEndian<u16>` - Zero-based index into the insertion glyph table. The number of glyphs
- `marked_insert_index: BigEndian<u16>` - Zero-based index into the insertion glyph table. The number of glyphs

**Methods:**

- `fn current_insert_index(self: &Self) -> u16` - Zero-based index into the insertion glyph table. The number of glyphs
- `fn marked_insert_index(self: &Self) -> u16` - Zero-based index into the insertion glyph table. The number of glyphs

**Traits:** Copy, Eq, Zeroable, AnyBitPattern, FixedSize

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



## read_fonts::tables::morx::InsertionSubtable

*Struct*

Insertion glyph substitution subtable.

**Generic Parameters:**
- 'a

**Fields:**
- `state_table: super::aat::ExtendedStateTable<'a, InsertionEntryData>`
- `glyphs: &'a [BigEndian<GlyphId16>]` - Insertion glyph table. The index and count of glyphs to insert is

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::morx::LigatureSubtable

*Struct*

Ligature glyph substitution subtable.

**Generic Parameters:**
- 'a

**Fields:**
- `state_table: super::aat::ExtendedStateTable<'a, BigEndian<u16>>`
- `ligature_actions: &'a [BigEndian<u32>]` - Contains the set of ligature stack actions, one for each state.
- `components: &'a [BigEndian<u16>]` - Array of component indices which are summed to determine the index
- `ligatures: &'a [BigEndian<GlyphId16>]` - Output ligature glyphs.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::morx::Morx

*Struct*

The [morx (Extended Glyph Metamorphosis)](https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6morx.html) table.

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> u16` - Version number of the extended glyph metamorphosis table (either 2 or 3).
- `fn n_chains(self: &Self) -> u32` - Number of metamorphosis chains contained in this table.
- `fn chains(self: &Self) -> VarLenArray<'a, Chain<'a>>`
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn unused_byte_range(self: &Self) -> Range<usize>`
- `fn n_chains_byte_range(self: &Self) -> Range<usize>`
- `fn chains_byte_range(self: &Self) -> Range<usize>`

**Traits:** TopLevelTable

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::morx::Subtable

*Struct*

A subtable in a `morx` chain.

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn length(self: &Self) -> u32` - Total subtable length, including this header.
- `fn coverage(self: &Self) -> u32` - Coverage flags and subtable type.
- `fn sub_feature_flags(self: &Self) -> u32` - The 32-bit mask identifying which subtable this is (the subtable being executed if the AND of this value and the processed defaultFlags is nonzero).
- `fn data(self: &Self) -> &'a [u8]` - Data for specific subtable.
- `fn length_byte_range(self: &Self) -> Range<usize>`
- `fn coverage_byte_range(self: &Self) -> Range<usize>`
- `fn sub_feature_flags_byte_range(self: &Self) -> Range<usize>`
- `fn data_byte_range(self: &Self) -> Range<usize>`
- `fn is_logical(self: &Self) -> bool` - If true, this subtable will process glyphs in logical order (or reverse
- `fn is_all_directions(self: &Self) -> bool` - If true, this subtable will be applied to both horizontal and vertical
- `fn is_backwards(self: &Self) -> bool` - If true, this subtable will process glyphs in descending order.
- `fn is_vertical(self: &Self) -> bool` - If true, this subtable will only be applied to vertical text.
- `fn kind(self: &Self) -> Result<SubtableKind<'a>, ReadError>` - Returns an enum representing the actual subtable data.

**Traits:** VarSize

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



## read_fonts::tables::morx::SubtableKind

*Enum*

The various `morx` subtable formats.

**Generic Parameters:**
- 'a

**Variants:**
- `Rearrangement(super::aat::ExtendedStateTable<'a>)`
- `Contextual(ContextualSubtable<'a>)`
- `Ligature(LigatureSubtable<'a>)`
- `NonContextual(super::aat::LookupU16<'a>)`
- `Insertion(InsertionSubtable<'a>)`

**Traits:** ReadArgs

**Trait Implementations:**

- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &<Self as >::Args) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



