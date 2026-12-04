**moxcms > transform**

# Module: transform

## Contents

**Structs**

- [`TransformOptions`](#transformoptions) - Declares additional transformation options

**Enums**

- [`BarycentricWeightScale`](#barycentricweightscale) - Barycentric interpolation weights size.
- [`InterpolationMethod`](#interpolationmethod) - Defines the interpolation method.
- [`Layout`](#layout) - Layout declares a data layout.

**Traits**

- [`InPlaceStage`](#inplacestage) - Helper for intermediate transformation stages
- [`InPlaceTransformExecutor`](#inplacetransformexecutor)
- [`Stage`](#stage) - Helper for intermediate transformation stages
- [`TransformExecutor`](#transformexecutor) - Transformation executor itself

**Type Aliases**

- [`Transform16BitExecutor`](#transform16bitexecutor)
- [`Transform8BitExecutor`](#transform8bitexecutor)
- [`TransformF32Executor`](#transformf32executor)
- [`TransformF64Executor`](#transformf64executor)

---

## moxcms::transform::BarycentricWeightScale

*Enum*

Barycentric interpolation weights size.

Bigger weights increases precision.

**Variants:**
- `Low` - Low scale weights is enough for common case.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## moxcms::transform::InPlaceStage

*Trait*

Helper for intermediate transformation stages

**Methods:**

- `transform`



## moxcms::transform::InPlaceTransformExecutor

*Trait*

**Methods:**

- `transform`



## moxcms::transform::InterpolationMethod

*Enum*

Defines the interpolation method.

All methods produce very close results that almost not possible to separate without
some automation tools.

This implementation chooses the fastest method as default.

**Variants:**
- `Linear` - Trilinear/Quadlinear interpolation

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## moxcms::transform::Layout

*Enum*

Layout declares a data layout.
For RGB it shows also the channel order.
To handle different data bit-depth appropriate executor must be used.
Cmyk8 uses the same layout as Rgba8.

**Variants:**
- `Rgb`
- `Rgba`
- `Cmyka`
- `Gray`
- `GrayAlpha`
- `Inks5`
- `Inks6`
- `Inks7`
- `Inks8`
- `Inks9`
- `Inks10`
- `Inks11`
- `Inks12`
- `Inks13`
- `Inks14`
- `Inks15`

**Methods:**

- `fn resolve(value: u8) -> Self`
- `fn r_i(self: Self) -> usize` - Returns Red channel index
- `fn g_i(self: Self) -> usize` - Returns Green channel index
- `fn b_i(self: Self) -> usize` - Returns Blue channel index
- `fn a_i(self: Self) -> usize`
- `fn has_alpha(self: Self) -> bool`
- `fn channels(self: Self) -> usize`

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **From**
  - `fn from(value: u8) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## moxcms::transform::Stage

*Trait*

Helper for intermediate transformation stages

**Methods:**

- `transform`



## moxcms::transform::Transform16BitExecutor

*Type Alias*: `dyn TransformExecutor`



## moxcms::transform::Transform8BitExecutor

*Type Alias*: `dyn TransformExecutor`



## moxcms::transform::TransformExecutor

*Trait*

Transformation executor itself

**Methods:**

- `transform`: Count of samples always must match.



## moxcms::transform::TransformF32Executor

*Type Alias*: `dyn TransformExecutor`



## moxcms::transform::TransformF64Executor

*Type Alias*: `dyn TransformExecutor`



## moxcms::transform::TransformOptions

*Struct*

Declares additional transformation options

**Fields:**
- `rendering_intent: crate::RenderingIntent`
- `allow_use_cicp_transfer: bool` - If set it will try to use Transfer Characteristics from CICP
- `prefer_fixed_point: bool` - Prefers fixed point where implemented as default.
- `interpolation_method: InterpolationMethod` - Interpolation method for 3D LUT
- `barycentric_weight_scale: BarycentricWeightScale` - Barycentric weights scale.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



