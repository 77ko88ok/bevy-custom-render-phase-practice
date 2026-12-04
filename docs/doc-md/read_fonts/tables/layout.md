**read_fonts > tables > layout**

# Module: tables::layout

## Contents

**Structs**

- [`ChainedClassSequenceRule`](#chainedclasssequencerule) - Part of [ChainedSequenceContextFormat2]
- [`ChainedClassSequenceRuleSet`](#chainedclasssequenceruleset) - Part of [ChainedSequenceContextFormat2]
- [`ChainedSequenceContextFormat1`](#chainedsequencecontextformat1) - [Chained Sequence Context Format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#chained-sequence-context-format-1-simple-glyph-contexts)
- [`ChainedSequenceContextFormat2`](#chainedsequencecontextformat2) - [Chained Sequence Context Format 2](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#chained-sequence-context-format-2-class-based-glyph-contexts)
- [`ChainedSequenceContextFormat3`](#chainedsequencecontextformat3) - [Chained Sequence Context Format 3](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#chained-sequence-context-format-3-coverage-based-glyph-contexts)
- [`ChainedSequenceRule`](#chainedsequencerule) - Part of [ChainedSequenceContextFormat1]
- [`ChainedSequenceRuleSet`](#chainedsequenceruleset) - Part of [ChainedSequenceContextFormat1]
- [`CharacterVariantParams`](#charactervariantparams) - featureParams for ['cv01'-'cv99'](https://docs.microsoft.com/en-us/typography/opentype/spec/features_ae#cv01-cv99)
- [`ClassDefFormat1`](#classdefformat1) - [Class Definition Table Format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#class-definition-table-format-1)
- [`ClassDefFormat2`](#classdefformat2) - [Class Definition Table Format 2](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#class-definition-table-format-2)
- [`ClassRangeRecord`](#classrangerecord) - Used in [ClassDefFormat2]
- [`ClassSequenceRule`](#classsequencerule) - Part of [SequenceContextFormat2]
- [`ClassSequenceRuleSet`](#classsequenceruleset) - Part of [SequenceContextFormat2]
- [`ConditionFormat1`](#conditionformat1) - [Condition Table Format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#condition-table-format-1-font-variation-axis-range): Font Variation Axis Range
- [`ConditionFormat2`](#conditionformat2) - [Condition Table Format 2](https://github.com/fonttools/fonttools/blob/5e6b12d12fa08abafbeb7570f47707fbedf69a45/Lib/fontTools/ttLib/tables/otData.py#L3237-L3255): Variation index
- [`ConditionFormat3`](#conditionformat3) - [Condition Table Format 3](https://github.com/fonttools/fonttools/blob/5e6b12d12fa08abafbeb7570f47707fbedf69a45/Lib/fontTools/ttLib/tables/otData.py#L3257-L3275): AND
- [`ConditionFormat4`](#conditionformat4) - [Condition Table Format 4](https://github.com/fonttools/fonttools/blob/5e6b12d12fa08abafbeb7570f47707fbedf69a45/Lib/fontTools/ttLib/tables/otData.py#L3276-L3295): OR
- [`ConditionFormat5`](#conditionformat5) - [Condition Table Format 5](https://github.com/fonttools/fonttools/blob/5e6b12d12fa08abafbeb7570f47707fbedf69a45/Lib/fontTools/ttLib/tables/otData.py#L3296-L3308): NOT
- [`ConditionSet`](#conditionset) - [ConditionSet Table](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#conditionset-table)
- [`CoverageFormat1`](#coverageformat1) - [Coverage Format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#coverage-format-1)
- [`CoverageFormat2`](#coverageformat2) - [Coverage Format 2](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#coverage-format-2)
- [`Device`](#device) - [Device Table](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#device-and-variationindex-tables)
- [`Feature`](#feature) - [Feature Table](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#feature-table)
- [`FeatureList`](#featurelist) - [Feature List Table](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#feature-list-table)
- [`FeatureRecord`](#featurerecord) - Part of [FeatureList]
- [`FeatureTableSubstitution`](#featuretablesubstitution) - [FeatureTableSubstitution Table](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#featuretablesubstitution-table)
- [`FeatureTableSubstitutionRecord`](#featuretablesubstitutionrecord) - Used in [FeatureTableSubstitution]
- [`FeatureVariationRecord`](#featurevariationrecord) - Part of [FeatureVariations]
- [`FeatureVariations`](#featurevariations) - [FeatureVariations Table](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#featurevariations-table)
- [`LangSys`](#langsys) - [Language System Table](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#language-system-table)
- [`LangSysRecord`](#langsysrecord)
- [`Lookup`](#lookup) - [Lookup Table](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#lookup-table)
- [`LookupList`](#lookuplist) - [Lookup List Table](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#lookup-list-table)
- [`RangeRecord`](#rangerecord) - Used in [CoverageFormat2]
- [`Script`](#script) - [Script Table](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#script-table-and-language-system-record)
- [`ScriptList`](#scriptlist) - [Script List Table](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#script-list-table-and-script-record)
- [`ScriptRecord`](#scriptrecord) - [Script Record](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#script-list-table-and-script-record)
- [`SequenceContextFormat1`](#sequencecontextformat1) - [Sequence Context Format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#sequence-context-format-1-simple-glyph-contexts)
- [`SequenceContextFormat2`](#sequencecontextformat2) - [Sequence Context Format 2](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#sequence-context-format-2-class-based-glyph-contexts)
- [`SequenceContextFormat3`](#sequencecontextformat3) - [Sequence Context Format 3](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#sequence-context-format-3-coverage-based-glyph-contexts)
- [`SequenceLookupRecord`](#sequencelookuprecord) - [Sequence Lookup Record](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#sequence-lookup-record)
- [`SequenceRule`](#sequencerule) - Part of [SequenceContextFormat1]
- [`SequenceRuleSet`](#sequenceruleset) - Part of [SequenceContextFormat1]
- [`SizeParams`](#sizeparams)
- [`StylisticSetParams`](#stylisticsetparams)
- [`TaggedElement`](#taggedelement) - Combination of a tag and a child table.
- [`VariationIndex`](#variationindex) - Variation index table

**Enums**

- [`ChainedSequenceContext`](#chainedsequencecontext)
- [`ClassDef`](#classdef) - A [Class Definition Table](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#class-definition-table)
- [`Condition`](#condition) - [Condition Table](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#condition-table)
- [`CoverageTable`](#coveragetable) - [Coverage Table](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#coverage-table)
- [`DeltaFormat`](#deltaformat) - [Device](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#device-and-variationindex-tables)
- [`DeviceOrVariationIndex`](#deviceorvariationindex) - Either a [Device] table (in a non-variable font) or a [VariationIndex] table (in a variable font)
- [`FeatureParams`](#featureparams) - An enum for different possible tables referenced by [Feature::feature_params_offset]
- [`SequenceContext`](#sequencecontext)
- [`Subtables`](#subtables) - an array of subtables, maybe behind extension lookups

**Traits**

- [`ExtensionLookup`](#extensionlookup) - A trait that abstracts the behaviour of an extension subtable

---

## read_fonts::tables::layout::ChainedClassSequenceRule

*Struct*

Part of [ChainedSequenceContextFormat2]

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn backtrack_glyph_count(self: &Self) -> u16` - Number of glyphs in the backtrack sequence
- `fn backtrack_sequence(self: &Self) -> &'a [BigEndian<u16>]` - Array of backtrack-sequence classes
- `fn input_glyph_count(self: &Self) -> u16` - Total number of glyphs in the input sequence
- `fn input_sequence(self: &Self) -> &'a [BigEndian<u16>]` - Array of input sequence classes, beginning with the second
- `fn lookahead_glyph_count(self: &Self) -> u16` - Number of glyphs in the lookahead sequence
- `fn lookahead_sequence(self: &Self) -> &'a [BigEndian<u16>]` - Array of lookahead-sequence classes
- `fn seq_lookup_count(self: &Self) -> u16` - Number of SequenceLookupRecords
- `fn seq_lookup_records(self: &Self) -> &'a [SequenceLookupRecord]` - Array of SequenceLookupRecords
- `fn backtrack_glyph_count_byte_range(self: &Self) -> Range<usize>`
- `fn backtrack_sequence_byte_range(self: &Self) -> Range<usize>`
- `fn input_glyph_count_byte_range(self: &Self) -> Range<usize>`
- `fn input_sequence_byte_range(self: &Self) -> Range<usize>`
- `fn lookahead_glyph_count_byte_range(self: &Self) -> Range<usize>`
- `fn lookahead_sequence_byte_range(self: &Self) -> Range<usize>`
- `fn seq_lookup_count_byte_range(self: &Self) -> Range<usize>`
- `fn seq_lookup_records_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::layout::ChainedClassSequenceRuleSet

*Struct*

Part of [ChainedSequenceContextFormat2]

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn chained_class_seq_rule_count(self: &Self) -> u16` - Number of ChainedClassSequenceRule tables
- `fn chained_class_seq_rule_offsets(self: &Self) -> &'a [BigEndian<Offset16>]` - Array of offsets to ChainedClassSequenceRule tables, from
- `fn chained_class_seq_rules(self: &Self) -> ArrayOfOffsets<'a, ChainedClassSequenceRule<'a>, Offset16>` - A dynamically resolving wrapper for [`chained_class_seq_rule_offsets`][Self::chained_class_seq_rule_offsets].
- `fn chained_class_seq_rule_count_byte_range(self: &Self) -> Range<usize>`
- `fn chained_class_seq_rule_offsets_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::layout::ChainedSequenceContext

*Enum*

**Generic Parameters:**
- 'a

**Variants:**
- `Format1(ChainedSequenceContextFormat1<'a>)`
- `Format2(ChainedSequenceContextFormat2<'a>)`
- `Format3(ChainedSequenceContextFormat3<'a>)`

**Methods:**

- `fn offset_data(self: &Self) -> FontData<'a>` - Return the `FontData` used to resolve offsets for this table.
- `fn format(self: &Self) -> u16` - Format identifier: format = 1

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`
- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::layout::ChainedSequenceContextFormat1

*Struct*

[Chained Sequence Context Format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#chained-sequence-context-format-1-simple-glyph-contexts)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Format identifier: format = 1
- `fn coverage_offset(self: &Self) -> Offset16` - Offset to Coverage table, from beginning of
- `fn coverage(self: &Self) -> Result<CoverageTable<'a>, ReadError>` - Attempt to resolve [`coverage_offset`][Self::coverage_offset].
- `fn chained_seq_rule_set_count(self: &Self) -> u16` - Number of ChainedSequenceRuleSet tables
- `fn chained_seq_rule_set_offsets(self: &Self) -> &'a [BigEndian<Nullable<Offset16>>]` - Array of offsets to ChainedSeqRuleSet tables, from beginning of
- `fn chained_seq_rule_sets(self: &Self) -> ArrayOfNullableOffsets<'a, ChainedSequenceRuleSet<'a>, Offset16>` - A dynamically resolving wrapper for [`chained_seq_rule_set_offsets`][Self::chained_seq_rule_set_offsets].
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn coverage_offset_byte_range(self: &Self) -> Range<usize>`
- `fn chained_seq_rule_set_count_byte_range(self: &Self) -> Range<usize>`
- `fn chained_seq_rule_set_offsets_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::layout::ChainedSequenceContextFormat2

*Struct*

[Chained Sequence Context Format 2](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#chained-sequence-context-format-2-class-based-glyph-contexts)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Format identifier: format = 2
- `fn coverage_offset(self: &Self) -> Offset16` - Offset to Coverage table, from beginning of
- `fn coverage(self: &Self) -> Result<CoverageTable<'a>, ReadError>` - Attempt to resolve [`coverage_offset`][Self::coverage_offset].
- `fn backtrack_class_def_offset(self: &Self) -> Offset16` - Offset to ClassDef table containing backtrack sequence context,
- `fn backtrack_class_def(self: &Self) -> Result<ClassDef<'a>, ReadError>` - Attempt to resolve [`backtrack_class_def_offset`][Self::backtrack_class_def_offset].
- `fn input_class_def_offset(self: &Self) -> Offset16` - Offset to ClassDef table containing input sequence context,
- `fn input_class_def(self: &Self) -> Result<ClassDef<'a>, ReadError>` - Attempt to resolve [`input_class_def_offset`][Self::input_class_def_offset].
- `fn lookahead_class_def_offset(self: &Self) -> Offset16` - Offset to ClassDef table containing lookahead sequence context,
- `fn lookahead_class_def(self: &Self) -> Result<ClassDef<'a>, ReadError>` - Attempt to resolve [`lookahead_class_def_offset`][Self::lookahead_class_def_offset].
- `fn chained_class_seq_rule_set_count(self: &Self) -> u16` - Number of ChainedClassSequenceRuleSet tables
- `fn chained_class_seq_rule_set_offsets(self: &Self) -> &'a [BigEndian<Nullable<Offset16>>]` - Array of offsets to ChainedClassSequenceRuleSet tables, from
- `fn chained_class_seq_rule_sets(self: &Self) -> ArrayOfNullableOffsets<'a, ChainedClassSequenceRuleSet<'a>, Offset16>` - A dynamically resolving wrapper for [`chained_class_seq_rule_set_offsets`][Self::chained_class_seq_rule_set_offsets].
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn coverage_offset_byte_range(self: &Self) -> Range<usize>`
- `fn backtrack_class_def_offset_byte_range(self: &Self) -> Range<usize>`
- `fn input_class_def_offset_byte_range(self: &Self) -> Range<usize>`
- `fn lookahead_class_def_offset_byte_range(self: &Self) -> Range<usize>`
- `fn chained_class_seq_rule_set_count_byte_range(self: &Self) -> Range<usize>`
- `fn chained_class_seq_rule_set_offsets_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::layout::ChainedSequenceContextFormat3

*Struct*

[Chained Sequence Context Format 3](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#chained-sequence-context-format-3-coverage-based-glyph-contexts)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Format identifier: format = 3
- `fn backtrack_glyph_count(self: &Self) -> u16` - Number of glyphs in the backtrack sequence
- `fn backtrack_coverage_offsets(self: &Self) -> &'a [BigEndian<Offset16>]` - Array of offsets to coverage tables for the backtrack sequence
- `fn backtrack_coverages(self: &Self) -> ArrayOfOffsets<'a, CoverageTable<'a>, Offset16>` - A dynamically resolving wrapper for [`backtrack_coverage_offsets`][Self::backtrack_coverage_offsets].
- `fn input_glyph_count(self: &Self) -> u16` - Number of glyphs in the input sequence
- `fn input_coverage_offsets(self: &Self) -> &'a [BigEndian<Offset16>]` - Array of offsets to coverage tables for the input sequence
- `fn input_coverages(self: &Self) -> ArrayOfOffsets<'a, CoverageTable<'a>, Offset16>` - A dynamically resolving wrapper for [`input_coverage_offsets`][Self::input_coverage_offsets].
- `fn lookahead_glyph_count(self: &Self) -> u16` - Number of glyphs in the lookahead sequence
- `fn lookahead_coverage_offsets(self: &Self) -> &'a [BigEndian<Offset16>]` - Array of offsets to coverage tables for the lookahead sequence
- `fn lookahead_coverages(self: &Self) -> ArrayOfOffsets<'a, CoverageTable<'a>, Offset16>` - A dynamically resolving wrapper for [`lookahead_coverage_offsets`][Self::lookahead_coverage_offsets].
- `fn seq_lookup_count(self: &Self) -> u16` - Number of SequenceLookupRecords
- `fn seq_lookup_records(self: &Self) -> &'a [SequenceLookupRecord]` - Array of SequenceLookupRecords
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn backtrack_glyph_count_byte_range(self: &Self) -> Range<usize>`
- `fn backtrack_coverage_offsets_byte_range(self: &Self) -> Range<usize>`
- `fn input_glyph_count_byte_range(self: &Self) -> Range<usize>`
- `fn input_coverage_offsets_byte_range(self: &Self) -> Range<usize>`
- `fn lookahead_glyph_count_byte_range(self: &Self) -> Range<usize>`
- `fn lookahead_coverage_offsets_byte_range(self: &Self) -> Range<usize>`
- `fn seq_lookup_count_byte_range(self: &Self) -> Range<usize>`
- `fn seq_lookup_records_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::layout::ChainedSequenceRule

*Struct*

Part of [ChainedSequenceContextFormat1]

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn backtrack_glyph_count(self: &Self) -> u16` - Number of glyphs in the backtrack sequence
- `fn backtrack_sequence(self: &Self) -> &'a [BigEndian<GlyphId16>]` - Array of backtrack glyph IDs
- `fn input_glyph_count(self: &Self) -> u16` - Number of glyphs in the input sequence
- `fn input_sequence(self: &Self) -> &'a [BigEndian<GlyphId16>]` - Array of input glyph IDs—start with second glyph
- `fn lookahead_glyph_count(self: &Self) -> u16` - Number of glyphs in the lookahead sequence
- `fn lookahead_sequence(self: &Self) -> &'a [BigEndian<GlyphId16>]` - Array of lookahead glyph IDs
- `fn seq_lookup_count(self: &Self) -> u16` - Number of SequenceLookupRecords
- `fn seq_lookup_records(self: &Self) -> &'a [SequenceLookupRecord]` - Array of SequenceLookupRecords
- `fn backtrack_glyph_count_byte_range(self: &Self) -> Range<usize>`
- `fn backtrack_sequence_byte_range(self: &Self) -> Range<usize>`
- `fn input_glyph_count_byte_range(self: &Self) -> Range<usize>`
- `fn input_sequence_byte_range(self: &Self) -> Range<usize>`
- `fn lookahead_glyph_count_byte_range(self: &Self) -> Range<usize>`
- `fn lookahead_sequence_byte_range(self: &Self) -> Range<usize>`
- `fn seq_lookup_count_byte_range(self: &Self) -> Range<usize>`
- `fn seq_lookup_records_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::layout::ChainedSequenceRuleSet

*Struct*

Part of [ChainedSequenceContextFormat1]

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn chained_seq_rule_count(self: &Self) -> u16` - Number of ChainedSequenceRule tables
- `fn chained_seq_rule_offsets(self: &Self) -> &'a [BigEndian<Offset16>]` - Array of offsets to ChainedSequenceRule tables, from beginning
- `fn chained_seq_rules(self: &Self) -> ArrayOfOffsets<'a, ChainedSequenceRule<'a>, Offset16>` - A dynamically resolving wrapper for [`chained_seq_rule_offsets`][Self::chained_seq_rule_offsets].
- `fn chained_seq_rule_count_byte_range(self: &Self) -> Range<usize>`
- `fn chained_seq_rule_offsets_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::layout::CharacterVariantParams

*Struct*

featureParams for ['cv01'-'cv99'](https://docs.microsoft.com/en-us/typography/opentype/spec/features_ae#cv01-cv99)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Format number is set to 0.
- `fn feat_ui_label_name_id(self: &Self) -> NameId` - The 'name' table name ID that specifies a string (or strings,
- `fn feat_ui_tooltip_text_name_id(self: &Self) -> NameId` - The 'name' table name ID that specifies a string (or strings,
- `fn sample_text_name_id(self: &Self) -> NameId` - The 'name' table name ID that specifies sample text that
- `fn num_named_parameters(self: &Self) -> u16` - Number of named parameters. (May be zero.)
- `fn first_param_ui_label_name_id(self: &Self) -> NameId` - The first 'name' table name ID used to specify strings for
- `fn char_count(self: &Self) -> u16` - The count of characters for which this feature provides glyph
- `fn character(self: &Self) -> &'a [BigEndian<Uint24>]` - The Unicode Scalar Value of the characters for which this
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn feat_ui_label_name_id_byte_range(self: &Self) -> Range<usize>`
- `fn feat_ui_tooltip_text_name_id_byte_range(self: &Self) -> Range<usize>`
- `fn sample_text_name_id_byte_range(self: &Self) -> Range<usize>`
- `fn num_named_parameters_byte_range(self: &Self) -> Range<usize>`
- `fn first_param_ui_label_name_id_byte_range(self: &Self) -> Range<usize>`
- `fn char_count_byte_range(self: &Self) -> Range<usize>`
- `fn character_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::layout::ClassDef

*Enum*

A [Class Definition Table](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#class-definition-table)

**Generic Parameters:**
- 'a

**Variants:**
- `Format1(ClassDefFormat1<'a>)`
- `Format2(ClassDefFormat2<'a>)`

**Methods:**

- `fn offset_data(self: &Self) -> FontData<'a>` - Return the `FontData` used to resolve offsets for this table.
- `fn class_format(self: &Self) -> u16` - Format identifier — format = 1
- `fn get<impl Into<GlyphId>>(self: &Self, gid: impl Trait) -> u16` - Get the class for this glyph id
- `fn iter(self: &Self) -> impl Trait` - Iterate over each glyph and its class.
- `fn population(self: &Self) -> usize` - Return the number of glyphs explicitly assigned to a class in this table
- `fn cost(self: &Self) -> u32` - Return the cost of looking up a glyph in this table
- `fn intersect_classes(self: &Self, glyphs: &IntSet<GlyphId>) -> IntSet<u16>` - Returns class values for the intersected glyphs of this table and input 'glyphs' set.
- `fn intersected_class_glyphs(self: &Self, glyphs: &IntSet<GlyphId>, class: u16) -> IntSet<GlyphId>` - Returns intersected glyphs of this table and input 'glyphs' set that are assgiend to input class value.

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::layout::ClassDefFormat1

*Struct*

[Class Definition Table Format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#class-definition-table-format-1)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn class_format(self: &Self) -> u16` - Format identifier — format = 1
- `fn start_glyph_id(self: &Self) -> GlyphId16` - First glyph ID of the classValueArray
- `fn glyph_count(self: &Self) -> u16` - Size of the classValueArray
- `fn class_value_array(self: &Self) -> &'a [BigEndian<u16>]` - Array of Class Values — one per glyph ID
- `fn class_format_byte_range(self: &Self) -> Range<usize>`
- `fn start_glyph_id_byte_range(self: &Self) -> Range<usize>`
- `fn glyph_count_byte_range(self: &Self) -> Range<usize>`
- `fn class_value_array_byte_range(self: &Self) -> Range<usize>`
- `fn get<impl Into<GlyphId>>(self: &Self, gid: impl Trait) -> u16` - Get the class for this glyph id
- `fn iter(self: &Self) -> impl Trait` - Iterate over each glyph and its class.
- `fn population(self: &Self) -> usize` - Return the number of glyphs explicitly assigned to a class in this table
- `fn cost(self: &Self) -> u32` - Return the cost of looking up a glyph in this table

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::layout::ClassDefFormat2

*Struct*

[Class Definition Table Format 2](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#class-definition-table-format-2)

**Generic Parameters:**
- 'a

**Methods:**

- `fn get<impl Into<GlyphId>>(self: &Self, gid: impl Trait) -> u16` - Get the class for this glyph id
- `fn iter(self: &Self) -> impl Trait` - Iterate over each glyph and its class.
- `fn population(self: &Self) -> usize` - Return the number of glyphs explicitly assigned to a class in this table
- `fn cost(self: &Self) -> u32` - Return the cost of looking up a glyph in this table
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn class_format(self: &Self) -> u16` - Format identifier — format = 2
- `fn class_range_count(self: &Self) -> u16` - Number of ClassRangeRecords
- `fn class_range_records(self: &Self) -> &'a [ClassRangeRecord]` - Array of ClassRangeRecords — ordered by startGlyphID
- `fn class_format_byte_range(self: &Self) -> Range<usize>`
- `fn class_range_count_byte_range(self: &Self) -> Range<usize>`
- `fn class_range_records_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::layout::ClassRangeRecord

*Struct*

Used in [ClassDefFormat2]

**Fields:**
- `start_glyph_id: BigEndian<GlyphId16>` - First glyph ID in the range
- `end_glyph_id: BigEndian<GlyphId16>` - Last glyph ID in the range
- `class: BigEndian<u16>` - Applied to all glyphs in the range

**Methods:**

- `fn start_glyph_id(self: &Self) -> GlyphId16` - First glyph ID in the range
- `fn end_glyph_id(self: &Self) -> GlyphId16` - Last glyph ID in the range
- `fn class(self: &Self) -> u16` - Applied to all glyphs in the range
- `fn population(self: &Self) -> usize` - Return the number of glyphs explicitly assigned to a class in this table

**Traits:** Eq, Zeroable, AnyBitPattern, FixedSize, Copy

**Trait Implementations:**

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
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::layout::ClassSequenceRule

*Struct*

Part of [SequenceContextFormat2]

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn glyph_count(self: &Self) -> u16` - Number of glyphs to be matched
- `fn seq_lookup_count(self: &Self) -> u16` - Number of SequenceLookupRecords
- `fn input_sequence(self: &Self) -> &'a [BigEndian<u16>]` - Sequence of classes to be matched to the input glyph sequence,
- `fn seq_lookup_records(self: &Self) -> &'a [SequenceLookupRecord]` - Array of SequenceLookupRecords
- `fn glyph_count_byte_range(self: &Self) -> Range<usize>`
- `fn seq_lookup_count_byte_range(self: &Self) -> Range<usize>`
- `fn input_sequence_byte_range(self: &Self) -> Range<usize>`
- `fn seq_lookup_records_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::layout::ClassSequenceRuleSet

*Struct*

Part of [SequenceContextFormat2]

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn class_seq_rule_count(self: &Self) -> u16` - Number of ClassSequenceRule tables
- `fn class_seq_rule_offsets(self: &Self) -> &'a [BigEndian<Offset16>]` - Array of offsets to ClassSequenceRule tables, from beginning of
- `fn class_seq_rules(self: &Self) -> ArrayOfOffsets<'a, ClassSequenceRule<'a>, Offset16>` - A dynamically resolving wrapper for [`class_seq_rule_offsets`][Self::class_seq_rule_offsets].
- `fn class_seq_rule_count_byte_range(self: &Self) -> Range<usize>`
- `fn class_seq_rule_offsets_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::layout::Condition

*Enum*

[Condition Table](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#condition-table)

Formats 2..5 are implementations of specification changes currently under debate at ISO for an OFF
update. For the time being the specification is <https://github.com/harfbuzz/boring-expansion-spec/blob/main/ConditionTree.md>.

**Generic Parameters:**
- 'a

**Variants:**
- `Format1AxisRange(ConditionFormat1<'a>)`
- `Format2VariableValue(ConditionFormat2<'a>)`
- `Format3And(ConditionFormat3<'a>)`
- `Format4Or(ConditionFormat4<'a>)`
- `Format5Negate(ConditionFormat5<'a>)`

**Methods:**

- `fn offset_data(self: &Self) -> FontData<'a>` - Return the `FontData` used to resolve offsets for this table.
- `fn format(self: &Self) -> u16` - Format, = 1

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



## read_fonts::tables::layout::ConditionFormat1

*Struct*

[Condition Table Format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#condition-table-format-1-font-variation-axis-range): Font Variation Axis Range

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Format, = 1
- `fn axis_index(self: &Self) -> u16` - Index (zero-based) for the variation axis within the 'fvar'
- `fn filter_range_min_value(self: &Self) -> F2Dot14` - Minimum value of the font variation instances that satisfy this
- `fn filter_range_max_value(self: &Self) -> F2Dot14` - Maximum value of the font variation instances that satisfy this
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn axis_index_byte_range(self: &Self) -> Range<usize>`
- `fn filter_range_min_value_byte_range(self: &Self) -> Range<usize>`
- `fn filter_range_max_value_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::layout::ConditionFormat2

*Struct*

[Condition Table Format 2](https://github.com/fonttools/fonttools/blob/5e6b12d12fa08abafbeb7570f47707fbedf69a45/Lib/fontTools/ttLib/tables/otData.py#L3237-L3255): Variation index

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Format, = 2
- `fn default_value(self: &Self) -> i16` - Value at default instance.
- `fn var_index(self: &Self) -> u32` - Variation index to vary the value based on current designspace location.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn default_value_byte_range(self: &Self) -> Range<usize>`
- `fn var_index_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::layout::ConditionFormat3

*Struct*

[Condition Table Format 3](https://github.com/fonttools/fonttools/blob/5e6b12d12fa08abafbeb7570f47707fbedf69a45/Lib/fontTools/ttLib/tables/otData.py#L3257-L3275): AND

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Format, = 3
- `fn condition_count(self: &Self) -> u8` - Number of conditions.
- `fn condition_offsets(self: &Self) -> &'a [BigEndian<Offset24>]` - Array of condition tables for this conjunction (AND) expression.
- `fn conditions(self: &Self) -> ArrayOfOffsets<'a, Condition<'a>, Offset24>` - A dynamically resolving wrapper for [`condition_offsets`][Self::condition_offsets].
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn condition_count_byte_range(self: &Self) -> Range<usize>`
- `fn condition_offsets_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::layout::ConditionFormat4

*Struct*

[Condition Table Format 4](https://github.com/fonttools/fonttools/blob/5e6b12d12fa08abafbeb7570f47707fbedf69a45/Lib/fontTools/ttLib/tables/otData.py#L3276-L3295): OR

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Format, = 4
- `fn condition_count(self: &Self) -> u8` - Number of conditions.
- `fn condition_offsets(self: &Self) -> &'a [BigEndian<Offset24>]` - Array of condition tables for this disjunction (OR) expression.
- `fn conditions(self: &Self) -> ArrayOfOffsets<'a, Condition<'a>, Offset24>` - A dynamically resolving wrapper for [`condition_offsets`][Self::condition_offsets].
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn condition_count_byte_range(self: &Self) -> Range<usize>`
- `fn condition_offsets_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::layout::ConditionFormat5

*Struct*

[Condition Table Format 5](https://github.com/fonttools/fonttools/blob/5e6b12d12fa08abafbeb7570f47707fbedf69a45/Lib/fontTools/ttLib/tables/otData.py#L3296-L3308): NOT

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Format, = 5
- `fn condition_offset(self: &Self) -> Offset24` - Condition to negate.
- `fn condition(self: &Self) -> Result<Condition<'a>, ReadError>` - Attempt to resolve [`condition_offset`][Self::condition_offset].
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn condition_offset_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::layout::ConditionSet

*Struct*

[ConditionSet Table](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#conditionset-table)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn condition_count(self: &Self) -> u16` - Number of conditions for this condition set.
- `fn condition_offsets(self: &Self) -> &'a [BigEndian<Offset32>]` - Array of offsets to condition tables, from beginning of the
- `fn conditions(self: &Self) -> ArrayOfOffsets<'a, Condition<'a>, Offset32>` - A dynamically resolving wrapper for [`condition_offsets`][Self::condition_offsets].
- `fn condition_count_byte_range(self: &Self) -> Range<usize>`
- `fn condition_offsets_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::layout::CoverageFormat1

*Struct*

[Coverage Format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#coverage-format-1)

**Generic Parameters:**
- 'a

**Methods:**

- `fn get<impl Into<GlyphId>>(self: &Self, gid: impl Trait) -> Option<u16>` - If this glyph is in the coverage table, returns its index
- `fn population(self: &Self) -> usize` - Return the number of glyphs in this table
- `fn cost(self: &Self) -> u32` - Return the cost of looking up a glyph in this table
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn coverage_format(self: &Self) -> u16` - Format identifier — format = 1
- `fn glyph_count(self: &Self) -> u16` - Number of glyphs in the glyph array
- `fn glyph_array(self: &Self) -> &'a [BigEndian<GlyphId16>]` - Array of glyph IDs — in numerical order
- `fn coverage_format_byte_range(self: &Self) -> Range<usize>`
- `fn glyph_count_byte_range(self: &Self) -> Range<usize>`
- `fn glyph_array_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::layout::CoverageFormat2

*Struct*

[Coverage Format 2](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#coverage-format-2)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn coverage_format(self: &Self) -> u16` - Format identifier — format = 2
- `fn range_count(self: &Self) -> u16` - Number of RangeRecords
- `fn range_records(self: &Self) -> &'a [RangeRecord]` - Array of glyph ranges — ordered by startGlyphID.
- `fn coverage_format_byte_range(self: &Self) -> Range<usize>`
- `fn range_count_byte_range(self: &Self) -> Range<usize>`
- `fn range_records_byte_range(self: &Self) -> Range<usize>`
- `fn get<impl Into<GlyphId>>(self: &Self, gid: impl Trait) -> Option<u16>` - If this glyph is in the coverage table, returns its index
- `fn population(self: &Self) -> usize` - Return the number of glyphs in this table
- `fn cost(self: &Self) -> u32` - Return the cost of looking up a glyph in this table

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::layout::CoverageTable

*Enum*

[Coverage Table](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#coverage-table)

**Generic Parameters:**
- 'a

**Variants:**
- `Format1(CoverageFormat1<'a>)`
- `Format2(CoverageFormat2<'a>)`

**Methods:**

- `fn iter(self: &Self) -> impl Trait`
- `fn get<impl Into<GlyphId>>(self: &Self, gid: impl Trait) -> Option<u16>` - If this glyph is in the coverage table, returns its index
- `fn intersects(self: &Self, glyphs: &IntSet<GlyphId>) -> bool` - Returns if this table contains at least one glyph in the 'glyphs' set.
- `fn intersect_set(self: &Self, glyphs: &IntSet<GlyphId>) -> IntSet<GlyphId>` - Returns the intersection of this table and input 'glyphs' set.
- `fn population(self: &Self) -> usize` - Return the number of glyphs in this table
- `fn cost(self: &Self) -> u32` - Return the cost of looking up a glyph in this table
- `fn offset_data(self: &Self) -> FontData<'a>` - Return the `FontData` used to resolve offsets for this table.
- `fn coverage_format(self: &Self) -> u16` - Format identifier — format = 1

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



## read_fonts::tables::layout::DeltaFormat

*Enum*

[Device](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#device-and-variationindex-tables)
delta formats

**Variants:**
- `Local2BitDeltas` - Signed 2-bit value, 8 values per uint16
- `Local4BitDeltas` - Signed 4-bit value, 4 values per uint16
- `Local8BitDeltas` - Signed 8-bit value, 2 values per uint16
- `VariationIndex` - VariationIndex table, contains a delta-set index pair.

**Methods:**

- `fn new(raw: u16) -> Self` - Create from a raw scalar.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Scalar**
  - `fn to_raw(self: Self) -> <Self as >::Raw`
  - `fn from_raw(raw: <Self as >::Raw) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## read_fonts::tables::layout::Device

*Struct*

[Device Table](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#device-and-variationindex-tables)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn start_size(self: &Self) -> u16` - Smallest size to correct, in ppem
- `fn end_size(self: &Self) -> u16` - Largest size to correct, in ppem
- `fn delta_format(self: &Self) -> DeltaFormat` - Format of deltaValue array data: 0x0001, 0x0002, or 0x0003
- `fn delta_value(self: &Self) -> &'a [BigEndian<u16>]` - Array of compressed data
- `fn start_size_byte_range(self: &Self) -> Range<usize>`
- `fn end_size_byte_range(self: &Self) -> Range<usize>`
- `fn delta_format_byte_range(self: &Self) -> Range<usize>`
- `fn delta_value_byte_range(self: &Self) -> Range<usize>`
- `fn iter(self: &Self) -> impl Trait` - Iterate over the decoded values for this device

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



## read_fonts::tables::layout::DeviceOrVariationIndex

*Enum*

Either a [Device] table (in a non-variable font) or a [VariationIndex] table (in a variable font)

**Generic Parameters:**
- 'a

**Variants:**
- `Device(Device<'a>)`
- `VariationIndex(VariationIndex<'a>)`

**Methods:**

- `fn offset_data(self: &Self) -> FontData<'a>` - Return the `FontData` used to resolve offsets for this table.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::layout::ExtensionLookup

*Trait*

A trait that abstracts the behaviour of an extension subtable

This is necessary because GPOS and GSUB have different concrete types
for their extension lookups.

**Methods:**

- `extension`



## read_fonts::tables::layout::Feature

*Struct*

[Feature Table](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#feature-table)

**Generic Parameters:**
- 'a

**Methods:**

- `fn read(data: FontData<'a>, feature_tag: Tag) -> Result<Self, ReadError>` - A constructor that requires additional arguments.
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn feature_params_offset(self: &Self) -> Nullable<Offset16>` - Offset from start of Feature table to FeatureParams table, if defined for the feature and present, else NULL
- `fn feature_params(self: &Self) -> Option<Result<FeatureParams<'a>, ReadError>>` - Attempt to resolve [`feature_params_offset`][Self::feature_params_offset].
- `fn lookup_index_count(self: &Self) -> u16` - Number of LookupList indices for this feature
- `fn lookup_list_indices(self: &Self) -> &'a [BigEndian<u16>]` - Array of indices into the LookupList — zero-based (first
- `fn feature_params_offset_byte_range(self: &Self) -> Range<usize>`
- `fn lookup_index_count_byte_range(self: &Self) -> Range<usize>`
- `fn lookup_list_indices_byte_range(self: &Self) -> Range<usize>`

**Traits:** ReadArgs

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Default**
  - `fn default() -> Self`
- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &Tag) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::layout::FeatureList

*Struct*

[Feature List Table](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#feature-list-table)

**Generic Parameters:**
- 'a

**Methods:**

- `fn get(self: &Self, index: u16) -> Result<TaggedElement<Feature<'a>>, ReadError>` - Returns the tag and feature at the given index.
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn feature_count(self: &Self) -> u16` - Number of FeatureRecords in this table
- `fn feature_records(self: &Self) -> &'a [FeatureRecord]` - Array of FeatureRecords — zero-based (first feature has
- `fn feature_count_byte_range(self: &Self) -> Range<usize>`
- `fn feature_records_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::layout::FeatureParams

*Enum*

An enum for different possible tables referenced by [Feature::feature_params_offset]

**Generic Parameters:**
- 'a

**Variants:**
- `StylisticSet(StylisticSetParams<'a>)`
- `Size(SizeParams<'a>)`
- `CharacterVariant(CharacterVariantParams<'a>)`

**Traits:** ReadArgs

**Trait Implementations:**

- **FontReadWithArgs**
  - `fn read_with_args(bytes: FontData<'a>, args: &Tag) -> Result<FeatureParams<'a>, ReadError>`



## read_fonts::tables::layout::FeatureRecord

*Struct*

Part of [FeatureList]

**Fields:**
- `feature_tag: BigEndian<Tag>` - 4-byte feature identification tag
- `feature_offset: BigEndian<Offset16>` - Offset to Feature table, from beginning of FeatureList

**Methods:**

- `fn feature_tag(self: &Self) -> Tag` - 4-byte feature identification tag
- `fn feature_offset(self: &Self) -> Offset16` - Offset to Feature table, from beginning of FeatureList
- `fn feature<'a>(self: &Self, data: FontData<'a>) -> Result<Feature<'a>, ReadError>` - Offset to Feature table, from beginning of FeatureList

**Traits:** Copy, Zeroable, AnyBitPattern, FixedSize

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## read_fonts::tables::layout::FeatureTableSubstitution

*Struct*

[FeatureTableSubstitution Table](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#featuretablesubstitution-table)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> MajorMinor` - Major & minor version of the table: (1, 0)
- `fn substitution_count(self: &Self) -> u16` - Number of feature table substitution records.
- `fn substitutions(self: &Self) -> &'a [FeatureTableSubstitutionRecord]` - Array of feature table substitution records.
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn substitution_count_byte_range(self: &Self) -> Range<usize>`
- `fn substitutions_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::layout::FeatureTableSubstitutionRecord

*Struct*

Used in [FeatureTableSubstitution]

**Fields:**
- `feature_index: BigEndian<u16>` - The feature table index to match.
- `alternate_feature_offset: BigEndian<Offset32>` - Offset to an alternate feature table, from start of the

**Methods:**

- `fn feature_index(self: &Self) -> u16` - The feature table index to match.
- `fn alternate_feature_offset(self: &Self) -> Offset32` - Offset to an alternate feature table, from start of the
- `fn alternate_feature<'a>(self: &Self, data: FontData<'a>) -> Result<Feature<'a>, ReadError>`

**Traits:** Zeroable, AnyBitPattern, FixedSize, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::layout::FeatureVariationRecord

*Struct*

Part of [FeatureVariations]

**Fields:**
- `condition_set_offset: BigEndian<Nullable<Offset32>>` - Offset to a condition set table, from beginning of
- `feature_table_substitution_offset: BigEndian<Nullable<Offset32>>` - Offset to a feature table substitution table, from beginning of

**Methods:**

- `fn condition_set_offset(self: &Self) -> Nullable<Offset32>` - Offset to a condition set table, from beginning of
- `fn condition_set<'a>(self: &Self, data: FontData<'a>) -> Option<Result<ConditionSet<'a>, ReadError>>` - Offset to a condition set table, from beginning of
- `fn feature_table_substitution_offset(self: &Self) -> Nullable<Offset32>` - Offset to a feature table substitution table, from beginning of
- `fn feature_table_substitution<'a>(self: &Self, data: FontData<'a>) -> Option<Result<FeatureTableSubstitution<'a>, ReadError>>` - Offset to a feature table substitution table, from beginning of

**Traits:** Zeroable, AnyBitPattern, FixedSize, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::layout::FeatureVariations

*Struct*

[FeatureVariations Table](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#featurevariations-table)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> MajorMinor`
- `fn feature_variation_record_count(self: &Self) -> u32` - Number of feature variation records.
- `fn feature_variation_records(self: &Self) -> &'a [FeatureVariationRecord]` - Array of feature variation records.
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn feature_variation_record_count_byte_range(self: &Self) -> Range<usize>`
- `fn feature_variation_records_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::layout::LangSys

*Struct*

[Language System Table](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#language-system-table)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn required_feature_index(self: &Self) -> u16` - Index of a feature required for this language system; if no
- `fn feature_index_count(self: &Self) -> u16` - Number of feature index values for this language system —
- `fn feature_indices(self: &Self) -> &'a [BigEndian<u16>]` - Array of indices into the FeatureList, in arbitrary order
- `fn lookup_order_offset_byte_range(self: &Self) -> Range<usize>`
- `fn required_feature_index_byte_range(self: &Self) -> Range<usize>`
- `fn feature_index_count_byte_range(self: &Self) -> Range<usize>`
- `fn feature_indices_byte_range(self: &Self) -> Range<usize>`
- `fn feature_index_for_tag(self: &Self, list: &FeatureList, tag: Tag) -> Option<u16>` - If the language system references a feature with the given tag,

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



## read_fonts::tables::layout::LangSysRecord

*Struct*

**Fields:**
- `lang_sys_tag: BigEndian<Tag>` - 4-byte LangSysTag identifier
- `lang_sys_offset: BigEndian<Offset16>` - Offset to LangSys table, from beginning of Script table

**Methods:**

- `fn lang_sys_tag(self: &Self) -> Tag` - 4-byte LangSysTag identifier
- `fn lang_sys_offset(self: &Self) -> Offset16` - Offset to LangSys table, from beginning of Script table
- `fn lang_sys<'a>(self: &Self, data: FontData<'a>) -> Result<LangSys<'a>, ReadError>` - Offset to LangSys table, from beginning of Script table

**Traits:** Copy, Zeroable, AnyBitPattern, FixedSize

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## read_fonts::tables::layout::Lookup

*Struct*

[Lookup Table](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#lookup-table)

**Generic Parameters:**
- 'a
- T

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn lookup_type(self: &Self) -> u16` - Different enumerations for GSUB and GPOS
- `fn lookup_flag(self: &Self) -> LookupFlag` - Lookup qualifiers
- `fn sub_table_count(self: &Self) -> u16` - Number of subtables for this lookup
- `fn subtable_offsets(self: &Self) -> &'a [BigEndian<Offset16>]` - Array of offsets to lookup subtables, from beginning of Lookup
- `fn subtables(self: &Self) -> ArrayOfOffsets<'a, T, Offset16>` - A dynamically resolving wrapper for [`subtable_offsets`][Self::subtable_offsets].
- `fn mark_filtering_set(self: &Self) -> Option<u16>` - Index (base 0) into GDEF mark glyph sets structure. This field
- `fn lookup_type_byte_range(self: &Self) -> Range<usize>`
- `fn lookup_flag_byte_range(self: &Self) -> Range<usize>`
- `fn sub_table_count_byte_range(self: &Self) -> Range<usize>`
- `fn subtable_offsets_byte_range(self: &Self) -> Range<usize>`
- `fn mark_filtering_set_byte_range(self: &Self) -> Range<usize>`
- `fn get_subtable(self: &Self, offset: Offset16) -> Result<T, ReadError>`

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



## read_fonts::tables::layout::LookupList

*Struct*

[Lookup List Table](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#lookup-list-table)

**Generic Parameters:**
- 'a
- T

**Methods:**

- `fn closure_lookups(self: &Self, glyph_set: &IntSet<GlyphId>, lookup_indices: & mut IntSet<u16>) -> Result<(), ReadError>`
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn lookup_count(self: &Self) -> u16` - Number of lookups in this table
- `fn lookup_offsets(self: &Self) -> &'a [BigEndian<Offset16>]` - Array of offsets to Lookup tables, from beginning of LookupList
- `fn lookups(self: &Self) -> ArrayOfOffsets<'a, T, Offset16>` - A dynamically resolving wrapper for [`lookup_offsets`][Self::lookup_offsets].
- `fn lookup_count_byte_range(self: &Self) -> Range<usize>`
- `fn lookup_offsets_byte_range(self: &Self) -> Range<usize>`
- `fn closure_lookups(self: &Self, glyph_set: &IntSet<GlyphId>, lookup_indices: & mut IntSet<u16>) -> Result<(), ReadError>`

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



## read_fonts::tables::layout::RangeRecord

*Struct*

Used in [CoverageFormat2]

**Fields:**
- `start_glyph_id: BigEndian<GlyphId16>` - First glyph ID in the range
- `end_glyph_id: BigEndian<GlyphId16>` - Last glyph ID in the range
- `start_coverage_index: BigEndian<u16>` - Coverage Index of first glyph ID in range

**Methods:**

- `fn iter(self: &Self) -> impl Trait`
- `fn intersects(self: &Self, glyphs: &IntSet<GlyphId>) -> bool` - Returns if this table contains at least one glyph in the 'glyphs' set.
- `fn population(self: &Self) -> usize` - Return the number of glyphs in this record
- `fn start_glyph_id(self: &Self) -> GlyphId16` - First glyph ID in the range
- `fn end_glyph_id(self: &Self) -> GlyphId16` - Last glyph ID in the range
- `fn start_coverage_index(self: &Self) -> u16` - Coverage Index of first glyph ID in range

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



## read_fonts::tables::layout::Script

*Struct*

[Script Table](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#script-table-and-language-system-record)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn default_lang_sys_offset(self: &Self) -> Nullable<Offset16>` - Offset to default LangSys table, from beginning of Script table
- `fn default_lang_sys(self: &Self) -> Option<Result<LangSys<'a>, ReadError>>` - Attempt to resolve [`default_lang_sys_offset`][Self::default_lang_sys_offset].
- `fn lang_sys_count(self: &Self) -> u16` - Number of LangSysRecords for this script — excluding the
- `fn lang_sys_records(self: &Self) -> &'a [LangSysRecord]` - Array of LangSysRecords, listed alphabetically by LangSys tag
- `fn default_lang_sys_offset_byte_range(self: &Self) -> Range<usize>`
- `fn lang_sys_count_byte_range(self: &Self) -> Range<usize>`
- `fn lang_sys_records_byte_range(self: &Self) -> Range<usize>`
- `fn lang_sys_index_for_tag(self: &Self, tag: Tag) -> Option<u16>` - If the script contains a language system with the given tag, returns
- `fn lang_sys(self: &Self, index: u16) -> Result<TaggedElement<LangSys<'a>>, ReadError>` - Returns the language system with the given index.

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



## read_fonts::tables::layout::ScriptList

*Struct*

[Script List Table](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#script-list-table-and-script-record)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn script_count(self: &Self) -> u16` - Number of ScriptRecords
- `fn script_records(self: &Self) -> &'a [ScriptRecord]` - Array of ScriptRecords, listed alphabetically by script tag
- `fn script_count_byte_range(self: &Self) -> Range<usize>`
- `fn script_records_byte_range(self: &Self) -> Range<usize>`
- `fn index_for_tag(self: &Self, tag: Tag) -> Option<u16>` - Returns the index of the script with the given tag.
- `fn get(self: &Self, index: u16) -> Result<TaggedElement<Script<'a>>, ReadError>` - Returns the tag and script at the given index.
- `fn select(self: &Self, tags: &[Tag]) -> Option<SelectedScript>` - Finds the first available script that matches one of the given tags.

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



## read_fonts::tables::layout::ScriptRecord

*Struct*

[Script Record](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#script-list-table-and-script-record)

**Fields:**
- `script_tag: BigEndian<Tag>` - 4-byte script tag identifier
- `script_offset: BigEndian<Offset16>` - Offset to Script table, from beginning of ScriptList

**Methods:**

- `fn script_tag(self: &Self) -> Tag` - 4-byte script tag identifier
- `fn script_offset(self: &Self) -> Offset16` - Offset to Script table, from beginning of ScriptList
- `fn script<'a>(self: &Self, data: FontData<'a>) -> Result<Script<'a>, ReadError>` - Offset to Script table, from beginning of ScriptList

**Traits:** Zeroable, AnyBitPattern, FixedSize, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::layout::SequenceContext

*Enum*

**Generic Parameters:**
- 'a

**Variants:**
- `Format1(SequenceContextFormat1<'a>)`
- `Format2(SequenceContextFormat2<'a>)`
- `Format3(SequenceContextFormat3<'a>)`

**Methods:**

- `fn offset_data(self: &Self) -> FontData<'a>` - Return the `FontData` used to resolve offsets for this table.
- `fn format(self: &Self) -> u16` - Format identifier: format = 1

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
- **Intersect**
  - `fn intersects(self: &Self, glyph_set: &IntSet<GlyphId>) -> Result<bool, ReadError>`



## read_fonts::tables::layout::SequenceContextFormat1

*Struct*

[Sequence Context Format 1](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#sequence-context-format-1-simple-glyph-contexts)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Format identifier: format = 1
- `fn coverage_offset(self: &Self) -> Offset16` - Offset to Coverage table, from beginning of
- `fn coverage(self: &Self) -> Result<CoverageTable<'a>, ReadError>` - Attempt to resolve [`coverage_offset`][Self::coverage_offset].
- `fn seq_rule_set_count(self: &Self) -> u16` - Number of SequenceRuleSet tables
- `fn seq_rule_set_offsets(self: &Self) -> &'a [BigEndian<Nullable<Offset16>>]` - Array of offsets to SequenceRuleSet tables, from beginning of
- `fn seq_rule_sets(self: &Self) -> ArrayOfNullableOffsets<'a, SequenceRuleSet<'a>, Offset16>` - A dynamically resolving wrapper for [`seq_rule_set_offsets`][Self::seq_rule_set_offsets].
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn coverage_offset_byte_range(self: &Self) -> Range<usize>`
- `fn seq_rule_set_count_byte_range(self: &Self) -> Range<usize>`
- `fn seq_rule_set_offsets_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::layout::SequenceContextFormat2

*Struct*

[Sequence Context Format 2](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#sequence-context-format-2-class-based-glyph-contexts)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Format identifier: format = 2
- `fn coverage_offset(self: &Self) -> Offset16` - Offset to Coverage table, from beginning of
- `fn coverage(self: &Self) -> Result<CoverageTable<'a>, ReadError>` - Attempt to resolve [`coverage_offset`][Self::coverage_offset].
- `fn class_def_offset(self: &Self) -> Offset16` - Offset to ClassDef table, from beginning of
- `fn class_def(self: &Self) -> Result<ClassDef<'a>, ReadError>` - Attempt to resolve [`class_def_offset`][Self::class_def_offset].
- `fn class_seq_rule_set_count(self: &Self) -> u16` - Number of ClassSequenceRuleSet tables
- `fn class_seq_rule_set_offsets(self: &Self) -> &'a [BigEndian<Nullable<Offset16>>]` - Array of offsets to ClassSequenceRuleSet tables, from beginning
- `fn class_seq_rule_sets(self: &Self) -> ArrayOfNullableOffsets<'a, ClassSequenceRuleSet<'a>, Offset16>` - A dynamically resolving wrapper for [`class_seq_rule_set_offsets`][Self::class_seq_rule_set_offsets].
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn coverage_offset_byte_range(self: &Self) -> Range<usize>`
- `fn class_def_offset_byte_range(self: &Self) -> Range<usize>`
- `fn class_seq_rule_set_count_byte_range(self: &Self) -> Range<usize>`
- `fn class_seq_rule_set_offsets_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::layout::SequenceContextFormat3

*Struct*

[Sequence Context Format 3](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#sequence-context-format-3-coverage-based-glyph-contexts)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u16` - Format identifier: format = 3
- `fn glyph_count(self: &Self) -> u16` - Number of glyphs in the input sequence
- `fn seq_lookup_count(self: &Self) -> u16` - Number of SequenceLookupRecords
- `fn coverage_offsets(self: &Self) -> &'a [BigEndian<Offset16>]` - Array of offsets to Coverage tables, from beginning of
- `fn coverages(self: &Self) -> ArrayOfOffsets<'a, CoverageTable<'a>, Offset16>` - A dynamically resolving wrapper for [`coverage_offsets`][Self::coverage_offsets].
- `fn seq_lookup_records(self: &Self) -> &'a [SequenceLookupRecord]` - Array of SequenceLookupRecords
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn glyph_count_byte_range(self: &Self) -> Range<usize>`
- `fn seq_lookup_count_byte_range(self: &Self) -> Range<usize>`
- `fn coverage_offsets_byte_range(self: &Self) -> Range<usize>`
- `fn seq_lookup_records_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::layout::SequenceLookupRecord

*Struct*

[Sequence Lookup Record](https://docs.microsoft.com/en-us/typography/opentype/spec/chapter2#sequence-lookup-record)

**Fields:**
- `sequence_index: BigEndian<u16>` - Index (zero-based) into the input glyph sequence
- `lookup_list_index: BigEndian<u16>` - Index (zero-based) into the LookupList

**Methods:**

- `fn sequence_index(self: &Self) -> u16` - Index (zero-based) into the input glyph sequence
- `fn lookup_list_index(self: &Self) -> u16` - Index (zero-based) into the LookupList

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



## read_fonts::tables::layout::SequenceRule

*Struct*

Part of [SequenceContextFormat1]

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn glyph_count(self: &Self) -> u16` - Number of glyphs in the input glyph sequence
- `fn seq_lookup_count(self: &Self) -> u16` - Number of SequenceLookupRecords
- `fn input_sequence(self: &Self) -> &'a [BigEndian<GlyphId16>]` - Array of input glyph IDs—starting with the second glyph
- `fn seq_lookup_records(self: &Self) -> &'a [SequenceLookupRecord]` - Array of Sequence lookup records
- `fn glyph_count_byte_range(self: &Self) -> Range<usize>`
- `fn seq_lookup_count_byte_range(self: &Self) -> Range<usize>`
- `fn input_sequence_byte_range(self: &Self) -> Range<usize>`
- `fn seq_lookup_records_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::layout::SequenceRuleSet

*Struct*

Part of [SequenceContextFormat1]

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn seq_rule_count(self: &Self) -> u16` - Number of SequenceRule tables
- `fn seq_rule_offsets(self: &Self) -> &'a [BigEndian<Offset16>]` - Array of offsets to SequenceRule tables, from beginning of the
- `fn seq_rules(self: &Self) -> ArrayOfOffsets<'a, SequenceRule<'a>, Offset16>` - A dynamically resolving wrapper for [`seq_rule_offsets`][Self::seq_rule_offsets].
- `fn seq_rule_count_byte_range(self: &Self) -> Range<usize>`
- `fn seq_rule_offsets_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::layout::SizeParams

*Struct*

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn design_size(self: &Self) -> u16` - The first value represents the design size in 720/inch units (decipoints).
- `fn identifier(self: &Self) -> u16` - The second value has no independent meaning, but serves as an identifier that associates fonts in a subfamily.
- `fn name_entry(self: &Self) -> u16` - The third value enables applications to use a single name for the subfamily identified by the second value.
- `fn range_start(self: &Self) -> u16` - The fourth and fifth values represent the small end of the recommended
- `fn range_end(self: &Self) -> u16`
- `fn design_size_byte_range(self: &Self) -> Range<usize>`
- `fn identifier_byte_range(self: &Self) -> Range<usize>`
- `fn name_entry_byte_range(self: &Self) -> Range<usize>`
- `fn range_start_byte_range(self: &Self) -> Range<usize>`
- `fn range_end_byte_range(self: &Self) -> Range<usize>`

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



## read_fonts::tables::layout::StylisticSetParams

*Struct*

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> u16`
- `fn ui_name_id(self: &Self) -> NameId` - The 'name' table name ID that specifies a string (or strings, for
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn ui_name_id_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::layout::Subtables

*Enum*

an array of subtables, maybe behind extension lookups

This is used to implement more ergonomic access to lookup subtables for
GPOS & GSUB lookup tables.

**Generic Parameters:**
- 'a
- T
- Ext

**Variants:**
- `Subtable(ArrayOfOffsets<'a, T>)`
- `Extension(ArrayOfOffsets<'a, Ext>)`

**Methods:**

- `fn len(self: &Self) -> usize` - The number of subtables in this collection
- `fn is_empty(self: &Self) -> bool`
- `fn get(self: &Self, idx: usize) -> Result<T, ReadError>` - Return the subtable at the given index
- `fn iter(self: &Self) -> impl Trait` - Return an iterator over all the subtables in the collection



## read_fonts::tables::layout::TaggedElement

*Struct*

Combination of a tag and a child table.

Used in script and feature lists where a data structure has an array
of records with each containing a tag and an offset to a table. This
allows us to provide convenience methods that return both values.

**Generic Parameters:**
- T

**Fields:**
- `tag: Tag`
- `element: T`

**Methods:**

- `fn new(tag: Tag, element: T) -> Self`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## read_fonts::tables::layout::VariationIndex

*Struct*

Variation index table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn delta_set_outer_index(self: &Self) -> u16` - A delta-set outer index — used to select an item variation
- `fn delta_set_inner_index(self: &Self) -> u16` - A delta-set inner index — used to select a delta-set row
- `fn delta_format(self: &Self) -> DeltaFormat` - Format, = 0x8000
- `fn delta_set_outer_index_byte_range(self: &Self) -> Range<usize>`
- `fn delta_set_inner_index_byte_range(self: &Self) -> Range<usize>`
- `fn delta_format_byte_range(self: &Self) -> Range<usize>`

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



