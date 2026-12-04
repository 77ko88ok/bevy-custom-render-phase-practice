**read_fonts > tables > gsub**

# Module: tables::gsub

## Contents

**Structs**

- [`AlternateSet`](#alternateset) - Part of [AlternateSubstFormat1]
- [`AlternateSubstFormat1`](#alternatesubstformat1) - [Alternate Substitution Format 1](https://learn.microsoft.com/en-us/typography/opentype/spec/gsub#31-alternate-substitution-format-1)
- [`ExtensionSubstFormat1`](#extensionsubstformat1) - [Extension Substitution Subtable Format 1](https://learn.microsoft.com/en-us/typography/opentype/spec/gsub#71-extension-substitution-subtable-format-1)
- [`Gsub`](#gsub) - [GSUB](https://learn.microsoft.com/en-us/typography/opentype/spec/gsub#gsub-header)
- [`Ligature`](#ligature) - Part of [LigatureSubstFormat1]
- [`LigatureSet`](#ligatureset) - Part of [LigatureSubstFormat1]
- [`LigatureSubstFormat1`](#ligaturesubstformat1) - [Ligature Substitution Format 1](https://learn.microsoft.com/en-us/typography/opentype/spec/gsub#41-ligature-substitution-format-1)
- [`MultipleSubstFormat1`](#multiplesubstformat1) - [Multiple Substitution Format 1](https://learn.microsoft.com/en-us/typography/opentype/spec/gsub#21-multiple-substitution-format-1)
- [`ReverseChainSingleSubstFormat1`](#reversechainsinglesubstformat1) - [Reverse Chaining Contextual Single Substitution Format 1](https://learn.microsoft.com/en-us/typography/opentype/spec/gsub#81-reverse-chaining-contextual-single-substitution-format-1-coverage-based-glyph-contexts)
- [`Sequence`](#sequence) - Part of [MultipleSubstFormat1]
- [`SingleSubstFormat1`](#singlesubstformat1) - [Single Substitution Format 1](https://learn.microsoft.com/en-us/typography/opentype/spec/gsub#11-single-substitution-format-1)
- [`SingleSubstFormat2`](#singlesubstformat2) - [Single Substitution Format 2](https://learn.microsoft.com/en-us/typography/opentype/spec/gsub#12-single-substitution-format-2)

**Enums**

- [`ExtensionSubtable`](#extensionsubtable) - A [GSUB Extension Substitution](https://learn.microsoft.com/en-us/typography/opentype/spec/gsub#ES) subtable
- [`SingleSubst`](#singlesubst) - LookupType 1: [Single Substitution](https://learn.microsoft.com/en-us/typography/opentype/spec/gsub#lookuptype-1-single-substitution-subtable) Subtable
- [`SubstitutionLookup`](#substitutionlookup) - A [GSUB Lookup](https://learn.microsoft.com/en-us/typography/opentype/spec/gsub#gsubLookupTypeEnum) subtable.
- [`SubstitutionSubtables`](#substitutionsubtables) - The subtables from a GPOS lookup.

**Type Aliases**

- [`SubstitutionChainContext`](#substitutionchaincontext) - A GSUB [ChainedSequenceContext]
- [`SubstitutionLookupList`](#substitutionlookuplist) - A typed GSUB [LookupList] table
- [`SubstitutionSequenceContext`](#substitutionsequencecontext) - A GSUB [SequenceContext]

---

## read_fonts::tables::gsub::AlternateSet

*Struct*

Part of [AlternateSubstFormat1]

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn glyph_count(self: &Self) -> u16` - Number of glyph IDs in the alternateGlyphIDs array
- `fn alternate_glyph_ids(self: &Self) -> &'a [BigEndian<GlyphId16>]` - Array of alternate glyph IDs, in arbitrary order
- `fn glyph_count_byte_range(self: &Self) -> Range<usize>`
- `fn alternate_glyph_ids_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::gsub::AlternateSubstFormat1

*Struct*

[Alternate Substitution Format 1](https://learn.microsoft.com/en-us/typography/opentype/spec/gsub#31-alternate-substitution-format-1)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn subst_format(self: &Self) -> u16` - Format identifier: format = 1
- `fn coverage_offset(self: &Self) -> Offset16` - Offset to Coverage table, from beginning of substitution
- `fn coverage(self: &Self) -> Result<CoverageTable<'a>, ReadError>` - Attempt to resolve [`coverage_offset`][Self::coverage_offset].
- `fn alternate_set_count(self: &Self) -> u16` - Number of AlternateSet tables
- `fn alternate_set_offsets(self: &Self) -> &'a [BigEndian<Offset16>]` - Array of offsets to AlternateSet tables. Offsets are from
- `fn alternate_sets(self: &Self) -> ArrayOfOffsets<'a, AlternateSet<'a>, Offset16>` - A dynamically resolving wrapper for [`alternate_set_offsets`][Self::alternate_set_offsets].
- `fn subst_format_byte_range(self: &Self) -> Range<usize>`
- `fn coverage_offset_byte_range(self: &Self) -> Range<usize>`
- `fn alternate_set_count_byte_range(self: &Self) -> Range<usize>`
- `fn alternate_set_offsets_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::gsub::ExtensionSubstFormat1

*Struct*

[Extension Substitution Subtable Format 1](https://learn.microsoft.com/en-us/typography/opentype/spec/gsub#71-extension-substitution-subtable-format-1)

**Generic Parameters:**
- 'a
- T

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn subst_format(self: &Self) -> u16` - Format identifier. Set to 1.
- `fn extension_lookup_type(self: &Self) -> u16` - Lookup type of subtable referenced by extensionOffset (that is,
- `fn extension_offset(self: &Self) -> Offset32` - Offset to the extension subtable, of lookup type
- `fn extension(self: &Self) -> Result<T, ReadError>` - Attempt to resolve [`extension_offset`][Self::extension_offset].
- `fn subst_format_byte_range(self: &Self) -> Range<usize>`
- `fn extension_lookup_type_byte_range(self: &Self) -> Range<usize>`
- `fn extension_offset_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`
- **ExtensionLookup**
  - `fn extension(self: &Self) -> Result<T, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::gsub::ExtensionSubtable

*Enum*

A [GSUB Extension Substitution](https://learn.microsoft.com/en-us/typography/opentype/spec/gsub#ES) subtable

**Generic Parameters:**
- 'a

**Variants:**
- `Single(ExtensionSubstFormat1<'a, SingleSubst<'a>>)`
- `Multiple(ExtensionSubstFormat1<'a, MultipleSubstFormat1<'a>>)`
- `Alternate(ExtensionSubstFormat1<'a, AlternateSubstFormat1<'a>>)`
- `Ligature(ExtensionSubstFormat1<'a, LigatureSubstFormat1<'a>>)`
- `Contextual(ExtensionSubstFormat1<'a, SubstitutionSequenceContext<'a>>)`
- `ChainContextual(ExtensionSubstFormat1<'a, SubstitutionChainContext<'a>>)`
- `Reverse(ExtensionSubstFormat1<'a, ReverseChainSingleSubstFormat1<'a>>)`

**Trait Implementations:**

- **FontRead**
  - `fn read(bytes: FontData<'a>) -> Result<Self, ReadError>`
- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::gsub::Gsub

*Struct*

[GSUB](https://learn.microsoft.com/en-us/typography/opentype/spec/gsub#gsub-header)

**Generic Parameters:**
- 'a

**Methods:**

- `fn closure_glyphs(self: &Self, lookups: &IntSet<u16>, glyphs: & mut IntSet<GlyphId>) -> Result<(), ReadError>` - Return the set of glyphs reachable from the input set via any substitution.
- `fn collect_lookups(self: &Self, feature_indices: &IntSet<u16>) -> Result<IntSet<u16>, ReadError>` - Return a set of lookups referenced by the specified features
- `fn collect_features(self: &Self, scripts: &IntSet<Tag>, languages: &IntSet<Tag>, features: &IntSet<Tag>) -> Result<IntSet<u16>, ReadError>` - Return a set of all feature indices underneath the specified scripts, languages and features
- `fn closure_lookups(self: &Self, glyphs: &IntSet<GlyphId>, lookup_indices: & mut IntSet<u16>) -> Result<(), ReadError>` - Update the set of lookup indices with all lookups reachable from specified glyph set and lookup_indices.
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> MajorMinor` - The major and minor version of the GSUB table, as a tuple (u16, u16)
- `fn script_list_offset(self: &Self) -> Offset16` - Offset to ScriptList table, from beginning of GSUB table
- `fn script_list(self: &Self) -> Result<ScriptList<'a>, ReadError>` - Attempt to resolve [`script_list_offset`][Self::script_list_offset].
- `fn feature_list_offset(self: &Self) -> Offset16` - Offset to FeatureList table, from beginning of GSUB table
- `fn feature_list(self: &Self) -> Result<FeatureList<'a>, ReadError>` - Attempt to resolve [`feature_list_offset`][Self::feature_list_offset].
- `fn lookup_list_offset(self: &Self) -> Offset16` - Offset to LookupList table, from beginning of GSUB table
- `fn lookup_list(self: &Self) -> Result<SubstitutionLookupList<'a>, ReadError>` - Attempt to resolve [`lookup_list_offset`][Self::lookup_list_offset].
- `fn feature_variations_offset(self: &Self) -> Option<Nullable<Offset32>>` - Offset to FeatureVariations table, from beginning of the GSUB
- `fn feature_variations(self: &Self) -> Option<Result<FeatureVariations<'a>, ReadError>>` - Attempt to resolve [`feature_variations_offset`][Self::feature_variations_offset].
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn script_list_offset_byte_range(self: &Self) -> Range<usize>`
- `fn feature_list_offset_byte_range(self: &Self) -> Range<usize>`
- `fn lookup_list_offset_byte_range(self: &Self) -> Range<usize>`
- `fn feature_variations_offset_byte_range(self: &Self) -> Range<usize>`

**Traits:** TopLevelTable

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::gsub::Ligature

*Struct*

Part of [LigatureSubstFormat1]

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn ligature_glyph(self: &Self) -> GlyphId16` - glyph ID of ligature to substitute
- `fn component_count(self: &Self) -> u16` - Number of components in the ligature
- `fn component_glyph_ids(self: &Self) -> &'a [BigEndian<GlyphId16>]` - Array of component glyph IDs — start with the second
- `fn ligature_glyph_byte_range(self: &Self) -> Range<usize>`
- `fn component_count_byte_range(self: &Self) -> Range<usize>`
- `fn component_glyph_ids_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Default**
  - `fn default() -> Self`
- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::gsub::LigatureSet

*Struct*

Part of [LigatureSubstFormat1]

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn ligature_count(self: &Self) -> u16` - Number of Ligature tables
- `fn ligature_offsets(self: &Self) -> &'a [BigEndian<Offset16>]` - Array of offsets to Ligature tables. Offsets are from beginning
- `fn ligatures(self: &Self) -> ArrayOfOffsets<'a, Ligature<'a>, Offset16>` - A dynamically resolving wrapper for [`ligature_offsets`][Self::ligature_offsets].
- `fn ligature_count_byte_range(self: &Self) -> Range<usize>`
- `fn ligature_offsets_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::gsub::LigatureSubstFormat1

*Struct*

[Ligature Substitution Format 1](https://learn.microsoft.com/en-us/typography/opentype/spec/gsub#41-ligature-substitution-format-1)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn subst_format(self: &Self) -> u16` - Format identifier: format = 1
- `fn coverage_offset(self: &Self) -> Offset16` - Offset to Coverage table, from beginning of substitution
- `fn coverage(self: &Self) -> Result<CoverageTable<'a>, ReadError>` - Attempt to resolve [`coverage_offset`][Self::coverage_offset].
- `fn ligature_set_count(self: &Self) -> u16` - Number of LigatureSet tables
- `fn ligature_set_offsets(self: &Self) -> &'a [BigEndian<Offset16>]` - Array of offsets to LigatureSet tables. Offsets are from
- `fn ligature_sets(self: &Self) -> ArrayOfOffsets<'a, LigatureSet<'a>, Offset16>` - A dynamically resolving wrapper for [`ligature_set_offsets`][Self::ligature_set_offsets].
- `fn subst_format_byte_range(self: &Self) -> Range<usize>`
- `fn coverage_offset_byte_range(self: &Self) -> Range<usize>`
- `fn ligature_set_count_byte_range(self: &Self) -> Range<usize>`
- `fn ligature_set_offsets_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::gsub::MultipleSubstFormat1

*Struct*

[Multiple Substitution Format 1](https://learn.microsoft.com/en-us/typography/opentype/spec/gsub#21-multiple-substitution-format-1)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn subst_format(self: &Self) -> u16` - Format identifier: format = 1
- `fn coverage_offset(self: &Self) -> Offset16` - Offset to Coverage table, from beginning of substitution
- `fn coverage(self: &Self) -> Result<CoverageTable<'a>, ReadError>` - Attempt to resolve [`coverage_offset`][Self::coverage_offset].
- `fn sequence_count(self: &Self) -> u16` - Number of Sequence table offsets in the sequenceOffsets array
- `fn sequence_offsets(self: &Self) -> &'a [BigEndian<Offset16>]` - Array of offsets to Sequence tables. Offsets are from beginning
- `fn sequences(self: &Self) -> ArrayOfOffsets<'a, Sequence<'a>, Offset16>` - A dynamically resolving wrapper for [`sequence_offsets`][Self::sequence_offsets].
- `fn subst_format_byte_range(self: &Self) -> Range<usize>`
- `fn coverage_offset_byte_range(self: &Self) -> Range<usize>`
- `fn sequence_count_byte_range(self: &Self) -> Range<usize>`
- `fn sequence_offsets_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::gsub::ReverseChainSingleSubstFormat1

*Struct*

[Reverse Chaining Contextual Single Substitution Format 1](https://learn.microsoft.com/en-us/typography/opentype/spec/gsub#81-reverse-chaining-contextual-single-substitution-format-1-coverage-based-glyph-contexts)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn subst_format(self: &Self) -> u16` - Format identifier: format = 1
- `fn coverage_offset(self: &Self) -> Offset16` - Offset to Coverage table, from beginning of substitution
- `fn coverage(self: &Self) -> Result<CoverageTable<'a>, ReadError>` - Attempt to resolve [`coverage_offset`][Self::coverage_offset].
- `fn backtrack_glyph_count(self: &Self) -> u16` - Number of glyphs in the backtrack sequence.
- `fn backtrack_coverage_offsets(self: &Self) -> &'a [BigEndian<Offset16>]` - Array of offsets to coverage tables in backtrack sequence, in
- `fn backtrack_coverages(self: &Self) -> ArrayOfOffsets<'a, CoverageTable<'a>, Offset16>` - A dynamically resolving wrapper for [`backtrack_coverage_offsets`][Self::backtrack_coverage_offsets].
- `fn lookahead_glyph_count(self: &Self) -> u16` - Number of glyphs in lookahead sequence.
- `fn lookahead_coverage_offsets(self: &Self) -> &'a [BigEndian<Offset16>]` - Array of offsets to coverage tables in lookahead sequence, in
- `fn lookahead_coverages(self: &Self) -> ArrayOfOffsets<'a, CoverageTable<'a>, Offset16>` - A dynamically resolving wrapper for [`lookahead_coverage_offsets`][Self::lookahead_coverage_offsets].
- `fn glyph_count(self: &Self) -> u16` - Number of glyph IDs in the substituteGlyphIDs array.
- `fn substitute_glyph_ids(self: &Self) -> &'a [BigEndian<GlyphId16>]` - Array of substitute glyph IDs — ordered by Coverage index.
- `fn subst_format_byte_range(self: &Self) -> Range<usize>`
- `fn coverage_offset_byte_range(self: &Self) -> Range<usize>`
- `fn backtrack_glyph_count_byte_range(self: &Self) -> Range<usize>`
- `fn backtrack_coverage_offsets_byte_range(self: &Self) -> Range<usize>`
- `fn lookahead_glyph_count_byte_range(self: &Self) -> Range<usize>`
- `fn lookahead_coverage_offsets_byte_range(self: &Self) -> Range<usize>`
- `fn glyph_count_byte_range(self: &Self) -> Range<usize>`
- `fn substitute_glyph_ids_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::gsub::Sequence

*Struct*

Part of [MultipleSubstFormat1]

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn glyph_count(self: &Self) -> u16` - Number of glyph IDs in the substituteGlyphIDs array. This must
- `fn substitute_glyph_ids(self: &Self) -> &'a [BigEndian<GlyphId16>]` - String of glyph IDs to substitute
- `fn glyph_count_byte_range(self: &Self) -> Range<usize>`
- `fn substitute_glyph_ids_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::gsub::SingleSubst

*Enum*

LookupType 1: [Single Substitution](https://learn.microsoft.com/en-us/typography/opentype/spec/gsub#lookuptype-1-single-substitution-subtable) Subtable

**Generic Parameters:**
- 'a

**Variants:**
- `Format1(SingleSubstFormat1<'a>)`
- `Format2(SingleSubstFormat2<'a>)`

**Methods:**

- `fn offset_data(self: &Self) -> FontData<'a>` - Return the `FontData` used to resolve offsets for this table.
- `fn subst_format(self: &Self) -> u16` - Format identifier: format = 1
- `fn coverage_offset(self: &Self) -> Offset16` - Offset to Coverage table, from beginning of substitution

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
- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`



## read_fonts::tables::gsub::SingleSubstFormat1

*Struct*

[Single Substitution Format 1](https://learn.microsoft.com/en-us/typography/opentype/spec/gsub#11-single-substitution-format-1)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn subst_format(self: &Self) -> u16` - Format identifier: format = 1
- `fn coverage_offset(self: &Self) -> Offset16` - Offset to Coverage table, from beginning of substitution
- `fn coverage(self: &Self) -> Result<CoverageTable<'a>, ReadError>` - Attempt to resolve [`coverage_offset`][Self::coverage_offset].
- `fn delta_glyph_id(self: &Self) -> i16` - Add to original glyph ID to get substitute glyph ID
- `fn subst_format_byte_range(self: &Self) -> Range<usize>`
- `fn coverage_offset_byte_range(self: &Self) -> Range<usize>`
- `fn delta_glyph_id_byte_range(self: &Self) -> Range<usize>`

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
- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`



## read_fonts::tables::gsub::SingleSubstFormat2

*Struct*

[Single Substitution Format 2](https://learn.microsoft.com/en-us/typography/opentype/spec/gsub#12-single-substitution-format-2)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn subst_format(self: &Self) -> u16` - Format identifier: format = 2
- `fn coverage_offset(self: &Self) -> Offset16` - Offset to Coverage table, from beginning of substitution
- `fn coverage(self: &Self) -> Result<CoverageTable<'a>, ReadError>` - Attempt to resolve [`coverage_offset`][Self::coverage_offset].
- `fn glyph_count(self: &Self) -> u16` - Number of glyph IDs in the substituteGlyphIDs array
- `fn substitute_glyph_ids(self: &Self) -> &'a [BigEndian<GlyphId16>]` - Array of substitute glyph IDs — ordered by Coverage index
- `fn subst_format_byte_range(self: &Self) -> Range<usize>`
- `fn coverage_offset_byte_range(self: &Self) -> Range<usize>`
- `fn glyph_count_byte_range(self: &Self) -> Range<usize>`
- `fn substitute_glyph_ids_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::gsub::SubstitutionChainContext

*Type Alias*: `super::layout::ChainedSequenceContext<'a>`

A GSUB [ChainedSequenceContext]



## read_fonts::tables::gsub::SubstitutionLookup

*Enum*

A [GSUB Lookup](https://learn.microsoft.com/en-us/typography/opentype/spec/gsub#gsubLookupTypeEnum) subtable.

**Generic Parameters:**
- 'a

**Variants:**
- `Single(Lookup<'a, SingleSubst<'a>>)`
- `Multiple(Lookup<'a, MultipleSubstFormat1<'a>>)`
- `Alternate(Lookup<'a, AlternateSubstFormat1<'a>>)`
- `Ligature(Lookup<'a, LigatureSubstFormat1<'a>>)`
- `Contextual(Lookup<'a, SubstitutionSequenceContext<'a>>)`
- `ChainContextual(Lookup<'a, SubstitutionChainContext<'a>>)`
- `Extension(Lookup<'a, ExtensionSubtable<'a>>)`
- `Reverse(Lookup<'a, ReverseChainSingleSubstFormat1<'a>>)`

**Methods:**

- `fn lookup_flag(self: &Self) -> LookupFlag`
- `fn lookup_type(self: &Self) -> u16` - Different enumerations for GSUB and GPOS
- `fn mark_filtering_set(self: &Self) -> Option<u16>`
- `fn subtables(self: &Self) -> Result<SubstitutionSubtables<'a>, ReadError>` - Return the subtables for this lookup.

**Trait Implementations:**

- **FontRead**
  - `fn read(bytes: FontData<'a>) -> Result<Self, ReadError>`
- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::gsub::SubstitutionLookupList

*Type Alias*: `LookupList<'a, SubstitutionLookup<'a>>`

A typed GSUB [LookupList] table



## read_fonts::tables::gsub::SubstitutionSequenceContext

*Type Alias*: `super::layout::SequenceContext<'a>`

A GSUB [SequenceContext]



## read_fonts::tables::gsub::SubstitutionSubtables

*Enum*

The subtables from a GPOS lookup.

This type is a convenience that removes the need to dig into the
[`SubstitutionLookup`] enum in order to access subtables, and it also abstracts
away the distinction between extension and non-extension lookups.

**Generic Parameters:**
- 'a

**Variants:**
- `Single(super::layout::Subtables<'a, SingleSubst<'a>, ExtensionSubstFormat1<'a, SingleSubst<'a>>>)`
- `Multiple(super::layout::Subtables<'a, MultipleSubstFormat1<'a>, ExtensionSubstFormat1<'a, MultipleSubstFormat1<'a>>>)`
- `Alternate(super::layout::Subtables<'a, AlternateSubstFormat1<'a>, ExtensionSubstFormat1<'a, AlternateSubstFormat1<'a>>>)`
- `Ligature(super::layout::Subtables<'a, LigatureSubstFormat1<'a>, ExtensionSubstFormat1<'a, LigatureSubstFormat1<'a>>>)`
- `Contextual(super::layout::Subtables<'a, SubstitutionSequenceContext<'a>, ExtensionSubstFormat1<'a, SubstitutionSequenceContext<'a>>>)`
- `ChainContextual(super::layout::Subtables<'a, SubstitutionChainContext<'a>, ExtensionSubstFormat1<'a, SubstitutionChainContext<'a>>>)`
- `Reverse(super::layout::Subtables<'a, ReverseChainSingleSubstFormat1<'a>, ExtensionSubstFormat1<'a, ReverseChainSingleSubstFormat1<'a>>>)`
- `EmptyExtension` - An extension lookup did not have any subtables



