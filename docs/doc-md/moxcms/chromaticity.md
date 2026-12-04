**moxcms > chromaticity**

# Module: chromaticity

## Contents

**Structs**

- [`Chromaticity`](#chromaticity)

---

## moxcms::chromaticity::Chromaticity

*Struct*

**Fields:**
- `x: f32`
- `y: f32`

**Methods:**

- `fn new(x: f32, y: f32) -> Self`
- `fn to_xyz(self: &Self) -> Xyz` - Converts this chromaticity (`x`, `y`) to a tristimulus [`Xyz`] value,
- `fn to_scaled_xyzd(self: &Self) -> Xyzd` - Get the color representation with component sum `1`.
- `fn to_scaled_xyz(self: &Self) -> Xyz` - Get the color representation with component sum `1`.
- `fn to_xyzd(self: &Self) -> Xyzd`
- `fn to_xyyb(self: &Self) -> XyY`

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **XyYRepresentable**
  - `fn to_xyy(self: Self) -> XyY`
- **TryFrom**
  - `fn try_from(xyz: Xyz) -> Result<Self, <Self as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



