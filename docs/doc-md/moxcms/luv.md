**moxcms > luv**

# Module: luv

## Contents

**Structs**

- [`LCh`](#lch) - Representing a color in cylindrical CIE LCh(uv) color space
- [`Luv`](#luv) - Struct representing a color in CIE LUV, a.k.a. L\*u\*v\*, color space

---

## moxcms::luv::LCh

*Struct*

Representing a color in cylindrical CIE LCh(uv) color space

**Fields:**
- `l: f32` - The L\* value (achromatic luminance) of the colour in 0–100 range.
- `c: f32` - The C\*_uv value (chroma) of the colour.
- `h: f32` - The h_uv value (hue) of the colour measured in radians.

**Methods:**

- `fn taxicab_distance(self: &Self, other: Self) -> f32`
- `fn sqrt(self: &Self) -> LCh`
- `fn cbrt(self: &Self) -> LCh`
- `fn euclidean_distance(self: &Self, other: LCh) -> f32`
- `fn new(l: f32, c: f32, h: f32) -> Self`
- `fn from_luv(luv: Luv) -> Self` - Converts Lab to LCh(uv)
- `fn from_lab(lab: Lab) -> Self` - Converts Lab to LCh(ab)
- `fn from_xyz(xyz: Xyz) -> Self` - Computes LCh(uv)
- `fn from_xyz_lab(xyz: Xyz) -> Self` - Computes LCh(ab)
- `fn to_xyz(self: &Self) -> Xyz` - Converts LCh(uv) to Luv
- `fn to_xyz_lab(self: &Self) -> Xyz` - Converts LCh(ab) to Lab
- `fn to_luv(self: &Self) -> Luv`
- `fn to_lab(self: &Self) -> Lab`

**Traits:** Copy

**Trait Implementations:**

- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: LCh)`
- **Add**
  - `fn add(self: Self, rhs: LCh) -> LCh`
- **Pow**
  - `fn pow(self: Self, rhs: LCh) -> <Self as >::Output`
- **Sub**
  - `fn sub(self: Self, rhs: LCh) -> LCh`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: f32)`
- **Mul**
  - `fn mul(self: Self, rhs: LCh) -> LCh`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: LCh)`
- **Div**
  - `fn div(self: Self, rhs: LCh) -> LCh`
- **Default**
  - `fn default() -> Self`
- **Add**
  - `fn add(self: Self, rhs: f32) -> <Self as >::Output`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: f32)`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: LCh)`
- **Sub**
  - `fn sub(self: Self, rhs: f32) -> <Self as >::Output`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Mul**
  - `fn mul(self: Self, rhs: f32) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: f32)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: LCh)`
- **Div**
  - `fn div(self: Self, rhs: f32) -> <Self as >::Output`
- **Neg**
  - `fn neg(self: Self) -> <Self as >::Output`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool` - Compares two colors ignoring chromaticity if L\* is zero and hue if C\*
- **Pow**
  - `fn pow(self: Self, rhs: f32) -> <Self as >::Output`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: f32)`



## moxcms::luv::Luv

*Struct*

Struct representing a color in CIE LUV, a.k.a. L\*u\*v\*, color space

**Fields:**
- `l: f32` - The L\* value (achromatic luminance) of the colour in 0–100 range.
- `u: f32` - The u\* value of the colour.
- `v: f32` - The u\* value of the colour.

**Methods:**

- `fn taxicab_distance(self: &Self, other: Self) -> f32`
- `fn sqrt(self: &Self) -> Luv`
- `fn cbrt(self: &Self) -> Luv`
- `fn euclidean_distance(self: &Self, other: Luv) -> f32`
- `fn from_xyz(xyz: Xyz) -> Self` - Converts CIE XYZ to CIE Luv using D50 white point
- `fn to_xyz(self: &Self) -> Xyz` - To [Xyz] using D50 colorimetry
- `fn new(l: f32, u: f32, v: f32) -> Luv`

**Traits:** Copy

**Trait Implementations:**

- **Mul**
  - `fn mul(self: Self, rhs: f32) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: f32)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: Luv)`
- **Div**
  - `fn div(self: Self, rhs: f32) -> <Self as >::Output`
- **Neg**
  - `fn neg(self: Self) -> <Self as >::Output`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool` - Compares two colours ignoring chromaticity if L\* is zero.
- **Pow**
  - `fn pow(self: Self, rhs: f32) -> <Self as >::Output`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: f32)`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: Luv)`
- **Add**
  - `fn add(self: Self, rhs: Luv) -> Luv`
- **Pow**
  - `fn pow(self: Self, rhs: Luv) -> <Self as >::Output`
- **Sub**
  - `fn sub(self: Self, rhs: Luv) -> Luv`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: f32)`
- **Mul**
  - `fn mul(self: Self, rhs: Luv) -> Luv`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: Luv)`
- **Div**
  - `fn div(self: Self, rhs: Luv) -> Luv`
- **Default**
  - `fn default() -> Self`
- **Add**
  - `fn add(self: Self, rhs: f32) -> <Self as >::Output`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: f32)`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: Luv)`
- **Sub**
  - `fn sub(self: Self, rhs: f32) -> <Self as >::Output`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



