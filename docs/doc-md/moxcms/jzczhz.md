**moxcms > jzczhz**

# Module: jzczhz

## Contents

**Structs**

- [`Jzczhz`](#jzczhz) - Represents Jzazbz in polar coordinates as Jzczhz

---

## moxcms::jzczhz::Jzczhz

*Struct*

Represents Jzazbz in polar coordinates as Jzczhz

**Fields:**
- `jz: f32` - Jz(lightness) generally expects to be between `0.0..1.0`.
- `cz: f32` - Cz generally expects to be between `-1.0..1.0`.
- `hz: f32` - Hz generally expects to be between `-1.0..1.0`.

**Methods:**

- `fn new(jz: f32, cz: f32, hz: f32) -> Jzczhz` - Creates new instance of Jzczhz
- `fn from_jzazbz(jzazbz: Jzazbz) -> Jzczhz` - Converts Jzazbz to polar coordinates Jzczhz
- `fn to_jzazbz(self: &Self) -> Jzazbz` - Converts Jzczhz into Jzazbz
- `fn to_jzazbz_with_luminance(self: &Self) -> Jzazbz` - Converts Jzczhz into Jzazbz
- `fn to_xyz(self: &Self, display_luminance: f32) -> Xyz` - Converts Jzczhz to *Xyz*
- `fn from_xyz(xyz: Xyz) -> Jzczhz` - Converts [Xyz] to [Jzczhz]
- `fn from_xyz_with_display_luminance(xyz: Xyz, luminance: f32) -> Jzczhz` - Converts [Xyz] to [Jzczhz]
- `fn distance(self: &Self, other: Jzczhz) -> f32` - Computes distance for *Jzczhz*
- `fn euclidean_distance(self: &Self, other: Self) -> f32`
- `fn taxicab_distance(self: &Self, other: Self) -> f32`
- `fn sqrt(self: &Self) -> Jzczhz`
- `fn cbrt(self: &Self) -> Jzczhz`

**Traits:** Copy

**Trait Implementations:**

- **Div**
  - `fn div(self: Self, rhs: f32) -> <Self as >::Output`
- **Add**
  - `fn add(self: Self, rhs: Jzczhz) -> <Self as >::Output`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: f32)`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: Jzczhz)`
- **Sub**
  - `fn sub(self: Self, rhs: Jzczhz) -> <Self as >::Output`
- **Mul**
  - `fn mul(self: Self, rhs: Jzczhz) -> <Self as >::Output`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: f32)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: Jzczhz)`
- **Div**
  - `fn div(self: Self, rhs: Jzczhz) -> <Self as >::Output`
- **Pow**
  - `fn pow(self: Self, rhs: f32) -> <Self as >::Output`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: usize) -> & mut f32`
- **Pow**
  - `fn pow(self: Self, rhs: Jzczhz) -> <Self as >::Output`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: f32)`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: Jzczhz)`
- **Add**
  - `fn add(self: Self, rhs: f32) -> <Self as >::Output`
- **Neg**
  - `fn neg(self: Self) -> <Self as >::Output`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Sub**
  - `fn sub(self: Self, rhs: f32) -> <Self as >::Output`
- **Index**
  - `fn index(self: &Self, index: usize) -> &f32`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: f32)`
- **Mul**
  - `fn mul(self: Self, rhs: f32) -> <Self as >::Output`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: Jzczhz)`



