**icu_segmenter > provider**

# Module: provider

## Contents

**Structs**

- [`Baked`](#baked) - Baked data
- [`ComplexScriptULE`](#complexscriptule) - [`ULE`](zerovec::ule::ULE) type for ComplexScript

**Enums**

- [`ComplexScript`](#complexscript) - A complex script that requires special handling in the segmenter.

---

## icu_segmenter::provider::Baked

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
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::segmenter::provider::SegmenterBreakWordV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: $crate::DataRequest) -> Result<$crate::DataResponse<$crate::marker::NeverMarker<Y>>, $crate::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::segmenter::provider::SegmenterBreakSentenceOverrideV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::segmenter::provider::SegmenterBreakLineV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::segmenter::provider::SegmenterDictionaryExtendedV2>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::segmenter::provider::SegmenterBreakSentenceV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::segmenter::provider::SegmenterDictionaryAutoV2>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::segmenter::provider::SegmenterBreakWordOverrideV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::segmenter::provider::SegmenterBreakGraphemeClusterV1>, icu_provider::DataError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_segmenter::provider::ComplexScript

*Enum*

A complex script that requires special handling in the segmenter.

**Variants:**
- `None`
- `Myanmar`
- `ChineseOrJapanese`
- `Khmer`
- `Lao`
- `Thai`

**Traits:** ZeroMapKV, Copy

**Trait Implementations:**

- **AsULE**
  - `fn to_unaligned(self: Self) -> <Self as >::ULE`
  - `fn from_unaligned(other: <Self as >::ULE) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## icu_segmenter::provider::ComplexScriptULE

*Struct*

[`ULE`](zerovec::ule::ULE) type for ComplexScript

**Tuple Struct**: `()`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **ULE**
  - `fn validate_bytes(bytes: &[u8]) -> Result<(), zerovec::ule::UleError>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



