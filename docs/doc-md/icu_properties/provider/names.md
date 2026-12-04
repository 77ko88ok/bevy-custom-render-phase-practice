**icu_properties > provider > names**

# Module: provider::names

## Contents

**Structs**

- [`PropertyEnumToValueNameLinearMap`](#propertyenumtovaluenamelinearmap) - A mapping of property values to their names. A single instance of this map will only cover
- [`PropertyNameLongBidiClassV1`](#propertynamelongbidiclassv1) - `PropertyNameLongBidiClassV1`
- [`PropertyNameLongBlockV1`](#propertynamelongblockv1) - `PropertyNameLongBlockV1`
- [`PropertyNameLongEastAsianWidthV1`](#propertynamelongeastasianwidthv1) - `PropertyNameLongEastAsianWidthV1`
- [`PropertyNameLongGeneralCategoryV1`](#propertynamelonggeneralcategoryv1) - `PropertyNameLongGeneralCategoryV1`
- [`PropertyNameLongGraphemeClusterBreakV1`](#propertynamelonggraphemeclusterbreakv1) - `PropertyNameLongGraphemeClusterBreakV1`
- [`PropertyNameLongHangulSyllableTypeV1`](#propertynamelonghangulsyllabletypev1) - `PropertyNameLongHangulSyllableTypeV1`
- [`PropertyNameLongIndicConjunctBreakV1`](#propertynamelongindicconjunctbreakv1) - `PropertyNameLongIndicConjunctBreakV1`
- [`PropertyNameLongIndicSyllabicCategoryV1`](#propertynamelongindicsyllabiccategoryv1) - `PropertyNameLongIndicSyllabicCategoryV1`
- [`PropertyNameLongJoiningGroupV1`](#propertynamelongjoininggroupv1) - `PropertyNameLongJoiningGroupV1`
- [`PropertyNameLongJoiningTypeV1`](#propertynamelongjoiningtypev1) - `PropertyNameLongJoiningTypeV1`
- [`PropertyNameLongLineBreakV1`](#propertynamelonglinebreakv1) - `PropertyNameLongLineBreakV1`
- [`PropertyNameLongNumericTypeV1`](#propertynamelongnumerictypev1) - `PropertyNameLongNumericTypeV1`
- [`PropertyNameLongScriptV1`](#propertynamelongscriptv1) - `PropertyNameLongScriptV1`
- [`PropertyNameLongSentenceBreakV1`](#propertynamelongsentencebreakv1) - `PropertyNameLongSentenceBreakV1`
- [`PropertyNameLongVerticalOrientationV1`](#propertynamelongverticalorientationv1) - `PropertyNameLongVerticalOrientationV1`
- [`PropertyNameLongWordBreakV1`](#propertynamelongwordbreakv1) - `PropertyNameLongWordBreakV1`
- [`PropertyNameParseBidiClassV1`](#propertynameparsebidiclassv1) - `PropertyNameParseBidiClassV1`
- [`PropertyNameParseBlockV1`](#propertynameparseblockv1) - `PropertyNameParseBlockV1`
- [`PropertyNameParseCanonicalCombiningClassV1`](#propertynameparsecanonicalcombiningclassv1) - `PropertyNameParseCanonicalCombiningClassV1`
- [`PropertyNameParseEastAsianWidthV1`](#propertynameparseeastasianwidthv1) - `PropertyNameParseEastAsianWidthV1`
- [`PropertyNameParseGeneralCategoryMaskV1`](#propertynameparsegeneralcategorymaskv1) - `PropertyNameParseGeneralCategoryMaskV1`
- [`PropertyNameParseGeneralCategoryV1`](#propertynameparsegeneralcategoryv1) - `PropertyNameParseGeneralCategoryV1`
- [`PropertyNameParseGraphemeClusterBreakV1`](#propertynameparsegraphemeclusterbreakv1) - `PropertyNameParseGraphemeClusterBreakV1`
- [`PropertyNameParseHangulSyllableTypeV1`](#propertynameparsehangulsyllabletypev1) - `PropertyNameParseHangulSyllableTypeV1`
- [`PropertyNameParseIndicConjunctBreakV1`](#propertynameparseindicconjunctbreakv1) - `PropertyNameParseIndicConjunctBreakV1`
- [`PropertyNameParseIndicSyllabicCategoryV1`](#propertynameparseindicsyllabiccategoryv1) - `PropertyNameParseIndicSyllabicCategoryV1`
- [`PropertyNameParseJoiningGroupV1`](#propertynameparsejoininggroupv1) - `PropertyNameParseJoiningGroupV1`
- [`PropertyNameParseJoiningTypeV1`](#propertynameparsejoiningtypev1) - `PropertyNameParseJoiningTypeV1`
- [`PropertyNameParseLineBreakV1`](#propertynameparselinebreakv1) - `PropertyNameParseLineBreakV1`
- [`PropertyNameParseNumericTypeV1`](#propertynameparsenumerictypev1) - `PropertyNameParseNumericTypeV1`
- [`PropertyNameParseScriptV1`](#propertynameparsescriptv1) - `PropertyNameParseScriptV1`
- [`PropertyNameParseSentenceBreakV1`](#propertynameparsesentencebreakv1) - `PropertyNameParseSentenceBreakV1`
- [`PropertyNameParseVerticalOrientationV1`](#propertynameparseverticalorientationv1) - `PropertyNameParseVerticalOrientationV1`
- [`PropertyNameParseWordBreakV1`](#propertynameparsewordbreakv1) - `PropertyNameParseWordBreakV1`
- [`PropertyNameShortBidiClassV1`](#propertynameshortbidiclassv1) - `PropertyNameShortBidiClassV1`
- [`PropertyNameShortBlockV1`](#propertynameshortblockv1) - `PropertyNameShortBlockV1`
- [`PropertyNameShortEastAsianWidthV1`](#propertynameshorteastasianwidthv1) - `PropertyNameShortEastAsianWidthV1`
- [`PropertyNameShortGeneralCategoryV1`](#propertynameshortgeneralcategoryv1) - `PropertyNameShortGeneralCategoryV1`
- [`PropertyNameShortGraphemeClusterBreakV1`](#propertynameshortgraphemeclusterbreakv1) - `PropertyNameShortGraphemeClusterBreakV1`
- [`PropertyNameShortHangulSyllableTypeV1`](#propertynameshorthangulsyllabletypev1) - `PropertyNameShortHangulSyllableTypeV1`
- [`PropertyNameShortIndicConjunctBreakV1`](#propertynameshortindicconjunctbreakv1) - `PropertyNameShortIndicConjunctBreakV1`
- [`PropertyNameShortIndicSyllabicCategoryV1`](#propertynameshortindicsyllabiccategoryv1) - `PropertyNameShortIndicSyllabicCategoryV1`
- [`PropertyNameShortJoiningGroupV1`](#propertynameshortjoininggroupv1) - `PropertyNameShortJoiningGroupV1`
- [`PropertyNameShortJoiningTypeV1`](#propertynameshortjoiningtypev1) - `PropertyNameShortJoiningTypeV1`
- [`PropertyNameShortLineBreakV1`](#propertynameshortlinebreakv1) - `PropertyNameShortLineBreakV1`
- [`PropertyNameShortNumericTypeV1`](#propertynameshortnumerictypev1) - `PropertyNameShortNumericTypeV1`
- [`PropertyNameShortScriptV1`](#propertynameshortscriptv1) - `PropertyNameShortScriptV1`
- [`PropertyNameShortSentenceBreakV1`](#propertynameshortsentencebreakv1) - `PropertyNameShortSentenceBreakV1`
- [`PropertyNameShortVerticalOrientationV1`](#propertynameshortverticalorientationv1) - `PropertyNameShortVerticalOrientationV1`
- [`PropertyNameShortWordBreakV1`](#propertynameshortwordbreakv1) - `PropertyNameShortWordBreakV1`
- [`PropertyScriptToIcuScriptMap`](#propertyscripttoicuscriptmap) - A mapping of property values to their names. A single instance of this map will only cover
- [`PropertyValueNameToEnumMap`](#propertyvaluenametoenummap) - A set of characters and strings which share a particular property value.

---

## icu_properties::provider::names::PropertyEnumToValueNameLinearMap

*Struct*

A mapping of property values to their names. A single instance of this map will only cover
either long or short names, determined whilst loading data.

<div class="stab unstable">
🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
including in SemVer minor releases. While the serde representation of data structs is guaranteed
to be stable, their Rust representation might not be. Use with caution.
</div>

**Generic Parameters:**
- 'data

**Fields:**
- `map: zerovec::VarZeroVec<'data, str>` - A map from the value discriminant (the index) to the names, for mostly

**Traits:** MaybeAsVarULE

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **ZeroFrom**
  - `fn zero_from(this: &'zf PropertyEnumToValueNameLinearMap<'zf_inner>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Yokeable**
  - `fn transform(self: &'yoke Self) -> &'yoke <Self as >::Output`
  - `fn transform_owned(self: Self) -> <Self as >::Output`
  - `fn make(from: <Self as >::Output) -> Self`
  - `fn transform_mut<F>(self: &'yoke  mut Self, f: F)`



## icu_properties::provider::names::PropertyNameLongBidiClassV1

*Struct*

`PropertyNameLongBidiClassV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameLongBlockV1

*Struct*

`PropertyNameLongBlockV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameLongEastAsianWidthV1

*Struct*

`PropertyNameLongEastAsianWidthV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameLongGeneralCategoryV1

*Struct*

`PropertyNameLongGeneralCategoryV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameLongGraphemeClusterBreakV1

*Struct*

`PropertyNameLongGraphemeClusterBreakV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameLongHangulSyllableTypeV1

*Struct*

`PropertyNameLongHangulSyllableTypeV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::names::PropertyNameLongIndicConjunctBreakV1

*Struct*

`PropertyNameLongIndicConjunctBreakV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameLongIndicSyllabicCategoryV1

*Struct*

`PropertyNameLongIndicSyllabicCategoryV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::names::PropertyNameLongJoiningGroupV1

*Struct*

`PropertyNameLongJoiningGroupV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameLongJoiningTypeV1

*Struct*

`PropertyNameLongJoiningTypeV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameLongLineBreakV1

*Struct*

`PropertyNameLongLineBreakV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameLongNumericTypeV1

*Struct*

`PropertyNameLongNumericTypeV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::names::PropertyNameLongScriptV1

*Struct*

`PropertyNameLongScriptV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameLongSentenceBreakV1

*Struct*

`PropertyNameLongSentenceBreakV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameLongVerticalOrientationV1

*Struct*

`PropertyNameLongVerticalOrientationV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameLongWordBreakV1

*Struct*

`PropertyNameLongWordBreakV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameParseBidiClassV1

*Struct*

`PropertyNameParseBidiClassV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::names::PropertyNameParseBlockV1

*Struct*

`PropertyNameParseBlockV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameParseCanonicalCombiningClassV1

*Struct*

`PropertyNameParseCanonicalCombiningClassV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::names::PropertyNameParseEastAsianWidthV1

*Struct*

`PropertyNameParseEastAsianWidthV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameParseGeneralCategoryMaskV1

*Struct*

`PropertyNameParseGeneralCategoryMaskV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::names::PropertyNameParseGeneralCategoryV1

*Struct*

`PropertyNameParseGeneralCategoryV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameParseGraphemeClusterBreakV1

*Struct*

`PropertyNameParseGraphemeClusterBreakV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameParseHangulSyllableTypeV1

*Struct*

`PropertyNameParseHangulSyllableTypeV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameParseIndicConjunctBreakV1

*Struct*

`PropertyNameParseIndicConjunctBreakV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::names::PropertyNameParseIndicSyllabicCategoryV1

*Struct*

`PropertyNameParseIndicSyllabicCategoryV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameParseJoiningGroupV1

*Struct*

`PropertyNameParseJoiningGroupV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameParseJoiningTypeV1

*Struct*

`PropertyNameParseJoiningTypeV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::names::PropertyNameParseLineBreakV1

*Struct*

`PropertyNameParseLineBreakV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameParseNumericTypeV1

*Struct*

`PropertyNameParseNumericTypeV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::names::PropertyNameParseScriptV1

*Struct*

`PropertyNameParseScriptV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameParseSentenceBreakV1

*Struct*

`PropertyNameParseSentenceBreakV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameParseVerticalOrientationV1

*Struct*

`PropertyNameParseVerticalOrientationV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameParseWordBreakV1

*Struct*

`PropertyNameParseWordBreakV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameShortBidiClassV1

*Struct*

`PropertyNameShortBidiClassV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::names::PropertyNameShortBlockV1

*Struct*

`PropertyNameShortBlockV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::names::PropertyNameShortEastAsianWidthV1

*Struct*

`PropertyNameShortEastAsianWidthV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::names::PropertyNameShortGeneralCategoryV1

*Struct*

`PropertyNameShortGeneralCategoryV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameShortGraphemeClusterBreakV1

*Struct*

`PropertyNameShortGraphemeClusterBreakV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameShortHangulSyllableTypeV1

*Struct*

`PropertyNameShortHangulSyllableTypeV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameShortIndicConjunctBreakV1

*Struct*

`PropertyNameShortIndicConjunctBreakV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameShortIndicSyllabicCategoryV1

*Struct*

`PropertyNameShortIndicSyllabicCategoryV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameShortJoiningGroupV1

*Struct*

`PropertyNameShortJoiningGroupV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::names::PropertyNameShortJoiningTypeV1

*Struct*

`PropertyNameShortJoiningTypeV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::names::PropertyNameShortLineBreakV1

*Struct*

`PropertyNameShortLineBreakV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameShortNumericTypeV1

*Struct*

`PropertyNameShortNumericTypeV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyNameShortScriptV1

*Struct*

`PropertyNameShortScriptV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::names::PropertyNameShortSentenceBreakV1

*Struct*

`PropertyNameShortSentenceBreakV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::names::PropertyNameShortVerticalOrientationV1

*Struct*

`PropertyNameShortVerticalOrientationV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::names::PropertyNameShortWordBreakV1

*Struct*

`PropertyNameShortWordBreakV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::names::PropertyScriptToIcuScriptMap

*Struct*

A mapping of property values to their names. A single instance of this map will only cover
either long or short names, determined whilst loading data.

<div class="stab unstable">
🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
including in SemVer minor releases. While the serde representation of data structs is guaranteed
to be stable, their Rust representation might not be. Use with caution.
</div>

**Generic Parameters:**
- 'data

**Fields:**
- `map: zerovec::ZeroVec<'data, zerovec::ule::NichedOption<icu_locale_core::subtags::Script, 4>>` - A map from the value discriminant (the index) to the names, for mostly

**Traits:** MaybeAsVarULE

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **ZeroFrom**
  - `fn zero_from(this: &'zf PropertyScriptToIcuScriptMap<'zf_inner>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Yokeable**
  - `fn transform(self: &'yoke Self) -> &'yoke <Self as >::Output`
  - `fn transform_owned(self: Self) -> <Self as >::Output`
  - `fn make(from: <Self as >::Output) -> Self`
  - `fn transform_mut<F>(self: &'yoke  mut Self, f: F)`



## icu_properties::provider::names::PropertyValueNameToEnumMap

*Struct*

A set of characters and strings which share a particular property value.

<div class="stab unstable">
🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
including in SemVer minor releases. While the serde representation of data structs is guaranteed
to be stable, their Rust representation might not be. Use with caution.
</div>

**Generic Parameters:**
- 'data

**Fields:**
- `map: zerotrie::ZeroTrieSimpleAscii<zerovec::ZeroVec<'data, u8>>` - A map from names to their value discriminant

**Traits:** MaybeAsVarULE

**Trait Implementations:**

- **Yokeable**
  - `fn transform(self: &'yoke Self) -> &'yoke <Self as >::Output`
  - `fn transform_owned(self: Self) -> <Self as >::Output`
  - `fn make(from: <Self as >::Output) -> Self`
  - `fn transform_mut<F>(self: &'yoke  mut Self, f: F)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **ZeroFrom**
  - `fn zero_from(this: &'zf PropertyValueNameToEnumMap<'zf_inner>) -> Self`



