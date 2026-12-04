**moxcms > oklch**

# Module: oklch

## Contents

**Structs**

- [`Oklch`](#oklch) - Represents *Oklch* colorspace

---

## moxcms::oklch::Oklch

*Struct*

Represents *Oklch* colorspace

**Fields:**
- `l: f32` - Lightness
- `c: f32` - Chroma
- `h: f32` - Hue

**Methods:**

- `fn sqrt(self: &Self) -> Oklch`
- `fn cbrt(self: &Self) -> Oklch`
- `fn euclidean_distance(self: &Self, other: Self) -> f32`
- `fn new(l: f32, c: f32, h: f32) -> Oklch` - Creates new instance
- `fn from_linear_rgb(rgb: Rgb<f32>) -> Oklch` - Converts Linear [Rgb] into [Oklch]
- `fn to_linear_rgb(self: &Self) -> Rgb<f32>` - Converts [Oklch] into linear [Rgb]
- `fn from_oklab(oklab: Oklab) -> Oklch` - Converts *Oklab* to *Oklch*
- `fn to_oklab(self: &Self) -> Oklab` - Converts *Oklch* to *Oklab*
- `fn taxicab_distance(self: &Self, other: Self) -> f32`

**Traits:** Copy

**Trait Implementations:**

- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: f32)`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: Oklch)`
- **Sub**
  - `fn sub(self: Self, rhs: f32) -> <Self as >::Output`
- **Sub**
  - `fn sub(self: Self, rhs: Oklch) -> <Self as >::Output`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: f32)`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: f32)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: Oklch)`
- **Mul**
  - `fn mul(self: Self, rhs: f32) -> <Self as >::Output`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Neg**
  - `fn neg(self: Self) -> <Self as >::Output`
- **Mul**
  - `fn mul(self: Self, rhs: Oklch) -> <Self as >::Output`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: Oklch)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Pow**
  - `fn pow(self: Self, rhs: f32) -> <Self as >::Output`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: f32)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: Oklch)`
- **Add**
  - `fn add(self: Self, rhs: Self) -> Oklch`
- **Pow**
  - `fn pow(self: Self, rhs: Oklch) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Div**
  - `fn div(self: Self, rhs: f32) -> <Self as >::Output`
- **Add**
  - `fn add(self: Self, rhs: f32) -> Oklch`
- **Div**
  - `fn div(self: Self, rhs: Oklch) -> <Self as >::Output`



