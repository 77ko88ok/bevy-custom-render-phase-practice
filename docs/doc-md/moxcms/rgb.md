**moxcms > rgb**

# Module: rgb

## Contents

**Structs**

- [`Rgb`](#rgb) - Represents any RGB values

**Traits**

- [`FusedExp`](#fusedexp)
- [`FusedExp10`](#fusedexp10)
- [`FusedExp2`](#fusedexp2)
- [`FusedLog`](#fusedlog)
- [`FusedLog10`](#fusedlog10)
- [`FusedLog2`](#fusedlog2)
- [`FusedPow`](#fusedpow)

---

## moxcms::rgb::FusedExp

*Trait*

**Methods:**

- `f_exp`



## moxcms::rgb::FusedExp10

*Trait*

**Methods:**

- `f_exp10`



## moxcms::rgb::FusedExp2

*Trait*

**Methods:**

- `f_exp2`



## moxcms::rgb::FusedLog

*Trait*

**Methods:**

- `f_log`



## moxcms::rgb::FusedLog10

*Trait*

**Methods:**

- `f_log10`



## moxcms::rgb::FusedLog2

*Trait*

**Methods:**

- `f_log2`



## moxcms::rgb::FusedPow

*Trait*

**Methods:**

- `f_pow`



## moxcms::rgb::Rgb

*Struct*

Represents any RGB values

**Generic Parameters:**
- T

**Fields:**
- `r: T` - Red component
- `g: T` - Green component
- `b: T` - Blue component

**Methods:**

- `fn zeroed() -> Rgb<u16>`
- `fn capped() -> Rgb<u16>`
- `fn white() -> Rgb<u16>`
- `fn black() -> Rgb<u16>`
- `fn new(r: T, g: T, b: T) -> Rgb<T>`
- `fn round(self: Self) -> Rgb<T>`
- `fn dup(v: T) -> Rgb<T>`
- `fn to_vector(self: Self) -> Vector3<T>`
- `fn euclidean_distance(self: &Self, other: Rgb<T>) -> f32`
- `fn zeroed() -> Rgb<u8>`
- `fn capped() -> Rgb<u8>`
- `fn white() -> Rgb<u8>`
- `fn black() -> Rgb<u8>`
- `fn sqrt(self: &Self) -> Rgb<T>`
- `fn cbrt(self: &Self) -> Rgb<T>`
- `fn cast<V>(self: Self) -> Rgb<V>`
- `fn zeroed() -> Rgb<f64>`
- `fn ones() -> Rgb<f64>`
- `fn white() -> Rgb<f64>`
- `fn black() -> Rgb<f64>`
- `fn clamp(self: &Self, min_value: T, max_value: T) -> Rgb<T>` - Clamp function to clamp each channel within a given range
- `fn min(self: &Self, other_min: T) -> Rgb<T>` - Min function to define min
- `fn max(self: &Self, other_max: T) -> Rgb<T>` - Max function to define max
- `fn clamp_p(self: &Self, min_value: Rgb<T>, max_value: Rgb<T>) -> Rgb<T>` - Clamp function to clamp each channel within a given range
- `fn min_p(self: &Self, other_min: Rgb<T>) -> Rgb<T>` - Min function to define min
- `fn max_p(self: &Self, other_max: Rgb<T>) -> Rgb<T>` - Max function to define max
- `fn zeroed() -> Rgb<u32>`
- `fn capped() -> Rgb<u32>`
- `fn white() -> Rgb<u32>`
- `fn black() -> Rgb<u32>`
- `fn zeroed() -> Rgb<f32>`
- `fn ones() -> Rgb<f32>`
- `fn white() -> Rgb<f32>`
- `fn black() -> Rgb<f32>`
- `fn zeroed() -> Rgb<i32>`
- `fn capped() -> Rgb<i32>`
- `fn white() -> Rgb<i32>`
- `fn black() -> Rgb<i32>`
- `fn apply(self: &Self, matrix: Matrix3f) -> Rgb<f32>`
- `fn to_xyz(self: &Self, matrix: Matrix3f) -> Xyz`
- `fn is_out_of_gamut(self: &Self) -> bool`
- `fn abs(self: Self) -> Self`
- `fn zeroed() -> Rgb<i16>`
- `fn capped() -> Rgb<i16>`
- `fn white() -> Rgb<i16>`
- `fn black() -> Rgb<i16>`
- `fn mla(self: &Self, b: Rgb<T>, c: Rgb<T>) -> Rgb<T>`
- `fn zeroed() -> Rgb<i8>`
- `fn capped() -> Rgb<i8>`
- `fn white() -> Rgb<i8>`
- `fn black() -> Rgb<i8>`
- `fn taxicab_distance(self: &Self, other: Self) -> f32`

**Traits:** Copy

**Trait Implementations:**

- **Pow**
  - `fn pow(self: Self, rhs: T) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: u8)`
- **Add**
  - `fn add(self: Self, rhs: Self) -> <Self as >::Output`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: f32)`
- **FusedExp2**
  - `fn f_exp2(self: &Self) -> Rgb<f64>`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: u16)`
- **FusedExp**
  - `fn f_exp(self: &Self) -> Rgb<f32>`
- **Pow**
  - `fn pow(self: Self, rhs: Rgb<T>) -> <Self as >::Output`
- **Default**
  - `fn default() -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: f64)`
- **Sub**
  - `fn sub(self: Self, rhs: Self) -> <Self as >::Output`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: i16)`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: Self)`
- **FusedExp**
  - `fn f_exp(self: &Self) -> Rgb<f64>`
- **Index**
  - `fn index(self: &Self, index: usize) -> &T`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: u32)`
- **Sub**
  - `fn sub(self: Self, rhs: T) -> <Self as >::Output`
- **FusedLog10**
  - `fn f_log10(self: &Self) -> Rgb<f32>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: i8)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: i32)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: i8)`
- **Add**
  - `fn add(self: Self, rhs: T) -> <Self as >::Output`
- **FusedLog10**
  - `fn f_log10(self: &Self) -> Rgb<f64>`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: f32)`
- **FusedLog**
  - `fn f_log(self: &Self) -> Rgb<f32>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: u16)`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: f64)`
- **Div**
  - `fn div(self: Self, rhs: Self) -> <Self as >::Output`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: i16)`
- **FusedLog**
  - `fn f_log(self: &Self) -> Rgb<f64>`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: Self)`
- **FusedLog2**
  - `fn f_log2(self: &Self) -> Rgb<f32>`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: u32)`
- **Div**
  - `fn div(self: Self, rhs: T) -> <Self as >::Output`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: u8)`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: i32)`
- **FusedLog2**
  - `fn f_log2(self: &Self) -> Rgb<f64>`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: u8)`
- **Mul**
  - `fn mul(self: Self, rhs: Self) -> <Self as >::Output`
- **FusedPow**
  - `fn f_pow(self: &Self, power: Rgb<f32>) -> Rgb<f32>`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: f32)`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: u16)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: f64)`
- **Mul**
  - `fn mul(self: Self, rhs: T) -> <Self as >::Output`
- **FusedExp10**
  - `fn f_exp10(self: &Self) -> Rgb<f32>`
- **FusedPow**
  - `fn f_pow(self: &Self, power: Rgb<f64>) -> Rgb<f64>`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: i16)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: Self)`
- **Neg**
  - `fn neg(self: Self) -> <Self as >::Output`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: u32)`
- **FusedExp10**
  - `fn f_exp10(self: &Self) -> Rgb<f64>`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: i8)`
- **FusedExp2**
  - `fn f_exp2(self: &Self) -> Rgb<f32>`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: usize) -> & mut T`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: i32)`



