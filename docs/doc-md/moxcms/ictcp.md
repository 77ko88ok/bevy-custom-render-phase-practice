**moxcms > ictcp**

# Module: ictcp

## Contents

**Structs**

- [`ICtCp`](#ictcp)

---

## moxcms::ictcp::ICtCp

*Struct*

**Fields:**
- `i: f32` - Lightness
- `ct: f32` - Tritan
- `cp: f32` - Protan

**Methods:**

- `fn new(i: f32, ct: f32, cp: f32) -> ICtCp`
- `fn from_xyz(xyz: Xyz) -> ICtCp` - Converts XYZ D65 to ICtCp
- `fn from_linear_rgb(rgb: Rgb<f32>, matrix: Matrix3f) -> ICtCp` - Converts to [ICtCp] from linear light [Rgb]
- `fn to_linear_rgb(self: &Self, matrix: Matrix3f) -> Rgb<f32>` - Converts [ICtCp] to [Rgb]
- `fn to_xyz(self: &Self) -> Xyz` - Converts ICtCp to XYZ D65
- `fn prepare_to_lms(rgb_to_xyz: Matrix3f) -> Matrix3f` - Prepares RGB->LMS matrix

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



