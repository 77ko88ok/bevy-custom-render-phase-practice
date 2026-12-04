**moxcms > oklab**

# Module: oklab

## Contents

**Structs**

- [`Oklab`](#oklab) - Struct that represent *Oklab* colorspace

---

## moxcms::oklab::Oklab

*Struct*

Struct that represent *Oklab* colorspace

**Fields:**
- `l: f32` - All values in Oklab intended to be normalized \[0; 1\]
- `a: f32` - A value range \[-0.5; 0.5\]
- `b: f32` - B value range \[-0.5; 0.5\]

**Methods:**

- `fn euclidean_distance(self: &Self, other: Self) -> f32`
- `fn new(l: f32, a: f32, b: f32) -> Oklab`
- `fn from_linear_rgb(rgb: Rgb<f32>) -> Oklab` - Convert Linear Rgb to [Oklab]
- `fn to_linear_rgb(self: &Self) -> Rgb<f32>` - Converts to linear RGB
- `fn hybrid_distance(self: &Self, other: Self) -> f32`
- `fn taxicab_distance(self: &Self, other: Self) -> f32`
- `fn sqrt(self: &Self) -> Oklab`
- `fn cbrt(self: &Self) -> Oklab`

**Traits:** Copy

**Trait Implementations:**

- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: Oklab)`
- **Mul**
  - `fn mul(self: Self, rhs: f32) -> <Self as >::Output`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Neg**
  - `fn neg(self: Self) -> <Self as >::Output`
- **Mul**
  - `fn mul(self: Self, rhs: Oklab) -> <Self as >::Output`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: Oklab)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Pow**
  - `fn pow(self: Self, rhs: f32) -> <Self as >::Output`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: f32)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: Oklab)`
- **Add**
  - `fn add(self: Self, rhs: Self) -> Oklab`
- **Pow**
  - `fn pow(self: Self, rhs: Oklab) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Div**
  - `fn div(self: Self, rhs: f32) -> <Self as >::Output`
- **Add**
  - `fn add(self: Self, rhs: f32) -> Oklab`
- **Div**
  - `fn div(self: Self, rhs: Oklab) -> <Self as >::Output`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: f32)`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: Oklab)`
- **Sub**
  - `fn sub(self: Self, rhs: f32) -> <Self as >::Output`
- **Sub**
  - `fn sub(self: Self, rhs: Oklab) -> <Self as >::Output`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: f32)`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: f32)`



