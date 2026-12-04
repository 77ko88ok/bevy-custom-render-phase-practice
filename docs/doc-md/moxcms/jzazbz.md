**moxcms > jzazbz**

# Module: jzazbz

## Contents

**Structs**

- [`Jzazbz`](#jzazbz) - Represents Jzazbz

---

## moxcms::jzazbz::Jzazbz

*Struct*

Represents Jzazbz

**Fields:**
- `jz: f32` - Jz(lightness) generally expects to be between `0.0..1.0`.
- `az: f32` - Az generally expects to be between `-0.5..0.5`.
- `bz: f32` - Bz generally expects to be between `-0.5..0.5`.

**Methods:**

- `fn new(jz: f32, az: f32, bz: f32) -> Jzazbz` - Constructs new instance
- `fn from_xyz(xyz: Xyz) -> Jzazbz` - Creates new [Jzazbz] from CIE [Xyz].
- `fn from_xyz_with_display_luminance(xyz: Xyz, display_luminance: f32) -> Jzazbz` - Creates new [Jzazbz] from CIE [Xyz].
- `fn to_xyz(self: &Self, display_luminance: f32) -> Xyz` - Converts [Jzazbz] to [Xyz] D65
- `fn to_jzczhz(self: &Self) -> Jzczhz` - Converts into *Jzczhz*
- `fn euclidean_distance(self: &Self, other: Self) -> f32`
- `fn taxicab_distance(self: &Self, other: Self) -> f32`
- `fn sqrt(self: &Self) -> Jzazbz`
- `fn cbrt(self: &Self) -> Jzazbz`

**Traits:** Copy

**Trait Implementations:**

- **Sub**
  - `fn sub(self: Self, rhs: Jzazbz) -> <Self as >::Output`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: Jzazbz)`
- **Neg**
  - `fn neg(self: Self) -> <Self as >::Output`
- **Mul**
  - `fn mul(self: Self, rhs: Jzazbz) -> <Self as >::Output`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: f32)`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: Jzazbz)`
- **Div**
  - `fn div(self: Self, rhs: Jzazbz) -> <Self as >::Output`
- **Default**
  - `fn default() -> Self`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: Jzazbz)`
- **Mul**
  - `fn mul(self: Self, rhs: f32) -> <Self as >::Output`
- **Add**
  - `fn add(self: Self, rhs: f32) -> <Self as >::Output`
- **Index**
  - `fn index(self: &Self, index: usize) -> &f32`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: f32)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: usize) -> & mut f32`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Pow**
  - `fn pow(self: Self, rhs: f32) -> <Self as >::Output`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: f32)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Pow**
  - `fn pow(self: Self, rhs: Jzazbz) -> <Self as >::Output`
- **Div**
  - `fn div(self: Self, rhs: f32) -> <Self as >::Output`
- **Sub**
  - `fn sub(self: Self, rhs: f32) -> <Self as >::Output`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: f32)`
- **Add**
  - `fn add(self: Self, rhs: Jzazbz) -> <Self as >::Output`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: Jzazbz)`



