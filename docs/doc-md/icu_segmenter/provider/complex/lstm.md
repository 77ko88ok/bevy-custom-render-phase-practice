**icu_segmenter > provider > complex > lstm**

# Module: provider::complex::lstm

## Contents

**Structs**

- [`LstmDataFloat32`](#lstmdatafloat32) - The struct that stores a LSTM model.
- [`LstmMatrix1`](#lstmmatrix1) - The struct that stores a LSTM's matrix.
- [`LstmMatrix2`](#lstmmatrix2) - The struct that stores a LSTM's matrix.
- [`LstmMatrix3`](#lstmmatrix3) - The struct that stores a LSTM's matrix.

**Enums**

- [`LstmData`](#lstmdata) - The data to power the LSTM segmentation model.
- [`ModelType`](#modeltype) - The type of LSTM model

---

## icu_segmenter::provider::complex::lstm::LstmData

*Enum*

The data to power the LSTM segmentation model.

This data enum is extensible: more backends may be added in the future.
Old data can be used with newer code but not vice versa.

Examples of possible future extensions:

1. Variant to store data in 16 instead of 32 bits
2. Minor changes to the LSTM model, such as different forward/backward matrix sizes

<div class="stab unstable">
🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
including in SemVer minor releases. While the serde representation of data structs is guaranteed
to be stable, their Rust representation might not be. Use with caution.
</div>

**Generic Parameters:**
- 'data

**Variants:**
- `Float32(LstmDataFloat32<'data>)` - The data as matrices of zerovec f32 values.

**Traits:** MaybeAsVarULE

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Yokeable**
  - `fn transform(self: &'yoke Self) -> &'yoke <Self as >::Output`
  - `fn transform_owned(self: Self) -> <Self as >::Output`
  - `fn make(from: <Self as >::Output) -> Self`
  - `fn transform_mut<F>(self: &'yoke  mut Self, f: F)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **ZeroFrom**
  - `fn zero_from(this: &'zf LstmData<'zf_inner>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## icu_segmenter::provider::complex::lstm::LstmDataFloat32

*Struct*

The struct that stores a LSTM model.

<div class="stab unstable">
🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
including in SemVer minor releases. While the serde representation of data structs is guaranteed
to be stable, their Rust representation might not be. Use with caution.
</div>

**Generic Parameters:**
- 'data

**Trait Implementations:**

- **Yokeable**
  - `fn transform(self: &'yoke Self) -> &'yoke <Self as >::Output`
  - `fn transform_owned(self: Self) -> <Self as >::Output`
  - `fn make(from: <Self as >::Output) -> Self`
  - `fn transform_mut<F>(self: &'yoke  mut Self, f: F)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **ZeroFrom**
  - `fn zero_from(this: &'zf LstmDataFloat32<'zf_inner>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## icu_segmenter::provider::complex::lstm::LstmMatrix1

*Struct*

The struct that stores a LSTM's matrix.

<div class="stab unstable">
🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
including in SemVer minor releases. While the serde representation of data structs is guaranteed
to be stable, their Rust representation might not be. Use with caution.
</div>

**Generic Parameters:**
- 'data

**Trait Implementations:**

- **ZeroFrom**
  - `fn zero_from(this: &'zf LstmMatrix1<'zf_inner>) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Yokeable**
  - `fn transform(self: &'yoke Self) -> &'yoke <Self as >::Output`
  - `fn transform_owned(self: Self) -> <Self as >::Output`
  - `fn make(from: <Self as >::Output) -> Self`
  - `fn transform_mut<F>(self: &'yoke  mut Self, f: F)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## icu_segmenter::provider::complex::lstm::LstmMatrix2

*Struct*

The struct that stores a LSTM's matrix.

<div class="stab unstable">
🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
including in SemVer minor releases. While the serde representation of data structs is guaranteed
to be stable, their Rust representation might not be. Use with caution.
</div>

**Generic Parameters:**
- 'data

**Trait Implementations:**

- **ZeroFrom**
  - `fn zero_from(this: &'zf LstmMatrix2<'zf_inner>) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Yokeable**
  - `fn transform(self: &'yoke Self) -> &'yoke <Self as >::Output`
  - `fn transform_owned(self: Self) -> <Self as >::Output`
  - `fn make(from: <Self as >::Output) -> Self`
  - `fn transform_mut<F>(self: &'yoke  mut Self, f: F)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## icu_segmenter::provider::complex::lstm::LstmMatrix3

*Struct*

The struct that stores a LSTM's matrix.

<div class="stab unstable">
🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
including in SemVer minor releases. While the serde representation of data structs is guaranteed
to be stable, their Rust representation might not be. Use with caution.
</div>

**Generic Parameters:**
- 'data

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
- **ZeroFrom**
  - `fn zero_from(this: &'zf LstmMatrix3<'zf_inner>) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_segmenter::provider::complex::lstm::ModelType

*Enum*

The type of LSTM model

<div class="stab unstable">
🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
including in SemVer minor releases. While the serde representation of data structs is guaranteed
to be stable, their Rust representation might not be. Use with caution.
</div>

**Variants:**
- `Codepoints` - A model working on code points
- `GraphemeClusters` - A model working on grapheme clusters

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



