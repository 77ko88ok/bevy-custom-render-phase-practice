**icu_normalizer > provider**

# Module: provider

## Contents

**Structs**

- [`Baked`](#baked) - Baked data
- [`CanonicalCompositions`](#canonicalcompositions) - Non-Hangul canonical compositions
- [`DecompositionData`](#decompositiondata) - Decomposition data
- [`DecompositionTables`](#decompositiontables) - The expansion tables for cases where the decomposition isn't
- [`NonRecursiveDecompositionSupplement`](#nonrecursivedecompositionsupplement) - Non-recursive canonical decompositions that differ from
- [`NormalizerNfcV1`](#normalizernfcv1) - Marker for data for composition.
- [`NormalizerNfdDataV1`](#normalizernfddatav1) - Marker for data for canonical decomposition.
- [`NormalizerNfdSupplementV1`](#normalizernfdsupplementv1) - Marker for additional data for non-recusrsive composition.
- [`NormalizerNfdTablesV1`](#normalizernfdtablesv1) - Marker for additional data for canonical decomposition.
- [`NormalizerNfkdDataV1`](#normalizernfkddatav1) - Marker for data for compatibility decomposition.
- [`NormalizerNfkdTablesV1`](#normalizernfkdtablesv1) - Marker for additional data for compatibility decomposition.
- [`NormalizerUts46DataV1`](#normalizeruts46datav1) - Marker for data for UTS-46 decomposition.

---

## icu_normalizer::provider::Baked

*Struct*

Baked data

<div class="stab unstable">
🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
including in SemVer minor releases. In particular, the `DataProvider` implementations are only
guaranteed to match with this version's `*_unstable` providers. Use with caution.
</div>

**Unit Struct**

**Trait Implementations:**

- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::normalizer::provider::NormalizerUts46DataV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::normalizer::provider::NormalizerNfkdDataV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: $crate::DataRequest) -> Result<$crate::DataResponse<$crate::marker::NeverMarker<Y>>, $crate::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::normalizer::provider::NormalizerNfkdTablesV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::normalizer::provider::NormalizerNfdTablesV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::normalizer::provider::NormalizerNfdSupplementV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::normalizer::provider::NormalizerNfdDataV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::normalizer::provider::NormalizerNfcV1>, icu_provider::DataError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_normalizer::provider::CanonicalCompositions

*Struct*

Non-Hangul canonical compositions

<div class="stab unstable">
🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
including in SemVer minor releases. While the serde representation of data structs is guaranteed
to be stable, their Rust representation might not be. Use with caution.
</div>

**Generic Parameters:**
- 'data

**Fields:**
- `canonical_compositions: icu_collections::char16trie::Char16Trie<'data>` - Trie keys are two-`char` strings with the second

**Traits:** MaybeAsVarULE

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **ZeroFrom**
  - `fn zero_from(this: &'zf CanonicalCompositions<'zf_inner>) -> Self`
- **Yokeable**
  - `fn transform(self: &'yoke Self) -> &'yoke <Self as >::Output`
  - `fn transform_owned(self: Self) -> <Self as >::Output`
  - `fn make(from: <Self as >::Output) -> Self`
  - `fn transform_mut<F>(self: &'yoke  mut Self, f: F)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## icu_normalizer::provider::DecompositionData

*Struct*

Decomposition data

<div class="stab unstable">
🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
including in SemVer minor releases. While the serde representation of data structs is guaranteed
to be stable, their Rust representation might not be. Use with caution.
</div>

**Generic Parameters:**
- 'data

**Fields:**
- `trie: icu_collections::codepointtrie::CodePointTrie<'data, u32>` - Trie for decomposition.
- `passthrough_cap: u16` - The passthrough bounds of NFD/NFC are lowered to this

**Traits:** MaybeAsVarULE

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **ZeroFrom**
  - `fn zero_from(this: &'zf DecompositionData<'zf_inner>) -> Self`
- **Yokeable**
  - `fn transform(self: &'yoke Self) -> &'yoke <Self as >::Output`
  - `fn transform_owned(self: Self) -> <Self as >::Output`
  - `fn make(from: <Self as >::Output) -> Self`
  - `fn transform_mut<F>(self: &'yoke  mut Self, f: F)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_normalizer::provider::DecompositionTables

*Struct*

The expansion tables for cases where the decomposition isn't
contained in the trie value

<div class="stab unstable">
🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
including in SemVer minor releases. While the serde representation of data structs is guaranteed
to be stable, their Rust representation might not be. Use with caution.
</div>

**Generic Parameters:**
- 'data

**Fields:**
- `scalars16: zerovec::ZeroVec<'data, u16>` - Decompositions that are fully within the BMP
- `scalars24: zerovec::ZeroVec<'data, char>` - Decompositions with at least one character outside

**Traits:** MaybeAsVarULE

**Trait Implementations:**

- **ZeroFrom**
  - `fn zero_from(this: &'zf DecompositionTables<'zf_inner>) -> Self`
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



## icu_normalizer::provider::NonRecursiveDecompositionSupplement

*Struct*

Non-recursive canonical decompositions that differ from
`DecompositionData`.

<div class="stab unstable">
🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
including in SemVer minor releases. While the serde representation of data structs is guaranteed
to be stable, their Rust representation might not be. Use with caution.
</div>

**Generic Parameters:**
- 'data

**Fields:**
- `trie: icu_collections::codepointtrie::CodePointTrie<'data, u32>` - Trie for the supplementary non-recursive decompositions
- `scalars24: zerovec::ZeroVec<'data, char>` - Decompositions with at least one character outside

**Traits:** MaybeAsVarULE

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **ZeroFrom**
  - `fn zero_from(this: &'zf NonRecursiveDecompositionSupplement<'zf_inner>) -> Self`
- **Yokeable**
  - `fn transform(self: &'yoke Self) -> &'yoke <Self as >::Output`
  - `fn transform_owned(self: Self) -> <Self as >::Output`
  - `fn make(from: <Self as >::Output) -> Self`
  - `fn transform_mut<F>(self: &'yoke  mut Self, f: F)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## icu_normalizer::provider::NormalizerNfcV1

*Struct*

Marker for data for composition.

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_normalizer::provider::NormalizerNfdDataV1

*Struct*

Marker for data for canonical decomposition.

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_normalizer::provider::NormalizerNfdSupplementV1

*Struct*

Marker for additional data for non-recusrsive composition.

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_normalizer::provider::NormalizerNfdTablesV1

*Struct*

Marker for additional data for canonical decomposition.

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_normalizer::provider::NormalizerNfkdDataV1

*Struct*

Marker for data for compatibility decomposition.

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_normalizer::provider::NormalizerNfkdTablesV1

*Struct*

Marker for additional data for compatibility decomposition.

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_normalizer::provider::NormalizerUts46DataV1

*Struct*

Marker for data for UTS-46 decomposition.

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



