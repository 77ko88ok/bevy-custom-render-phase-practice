**moxcms > err**

# Module: err

## Contents

**Structs**

- [`MalformedSize`](#malformedsize)

**Enums**

- [`CmsError`](#cmserror)

---

## moxcms::err::CmsError

*Enum*

**Variants:**
- `LaneSizeMismatch`
- `LaneMultipleOfChannels`
- `InvalidProfile`
- `InvalidTrcCurve`
- `InvalidCicp`
- `CurveLutIsTooLarge`
- `ParametricCurveZeroDivision`
- `InvalidRenderingIntent`
- `DivisionByZero`
- `UnsupportedColorPrimaries(u8)`
- `UnsupportedTrc(u8)`
- `InvalidLayout`
- `UnsupportedProfileConnection`
- `BuildTransferFunction`
- `UnsupportedChannelConfiguration`
- `UnknownTag(u32)`
- `UnknownTagTypeDefinition(u32)`
- `UnsupportedLutRenderingIntent(crate::RenderingIntent)`
- `InvalidAtoBLut`
- `OverflowingError`
- `LUTTablesInvalidKind`
- `MalformedClut(MalformedSize)`
- `MalformedCurveLutTable(MalformedSize)`
- `InvalidInksCountForProfile`
- `MalformedTrcCurve(String)`
- `OutOfMemory(usize)`
- `IncorrectlyFormedLut(String)`

**Traits:** Error

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`



## moxcms::err::MalformedSize

*Struct*

**Fields:**
- `size: usize`
- `expected: usize`

**Traits:** Copy

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



