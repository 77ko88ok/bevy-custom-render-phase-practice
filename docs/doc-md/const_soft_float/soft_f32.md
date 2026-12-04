**const_soft_float > soft_f32**

# Module: soft_f32

## Contents

**Modules**

- [`add`](#add)
- [`cmp`](#cmp)
- [`copysign`](#copysign)
- [`cos`](#cos)
- [`div`](#div)
- [`floor`](#floor)
- [`impl_trait`](#impl_trait)
- [`mul`](#mul)
- [`pow`](#pow)
- [`round`](#round)
- [`sin`](#sin)
- [`sqrt`](#sqrt)
- [`trunc`](#trunc)

**Structs**

- [`SoftF32`](#softf32)

---

## const_soft_float::soft_f32::SoftF32

*Struct*

**Tuple Struct**: `(f32)`

**Methods:**

- `fn from_f32(a: f32) -> Self`
- `fn to_f32(self: Self) -> f32`
- `fn from_bits(a: u32) -> Self`
- `fn to_bits(self: Self) -> u32`
- `fn add(self: Self, rhs: Self) -> Self`
- `fn mul(self: Self, rhs: Self) -> Self`
- `fn div(self: Self, rhs: Self) -> Self`
- `fn cmp(self: Self, rhs: Self) -> Option<core::cmp::Ordering>`
- `fn neg(self: Self) -> Self`
- `fn sub(self: Self, rhs: Self) -> Self`
- `fn sqrt(self: Self) -> Self`
- `fn powi(self: Self, n: i32) -> Self`
- `fn copysign(self: Self, other: Self) -> Self`
- `fn trunc(self: Self) -> Self`
- `fn round(self: Self) -> Self`
- `fn floor(self: Self) -> Self`
- `fn sin(self: Self) -> Self`
- `fn cos(self: Self) -> Self`

**Traits:** Copy

**Trait Implementations:**

- **Mul**
  - `fn mul(self: Self, rhs: Self) -> <Self as >::Output`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: Self)`
- **Sub**
  - `fn sub(self: Self, rhs: Self) -> <Self as >::Output`
- **From**
  - `fn from(value: f32) -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: Self)`
- **Add**
  - `fn add(self: Self, rhs: Self) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Div**
  - `fn div(self: Self, rhs: Self) -> <Self as >::Output`



## Module: add



## Module: cmp



## Module: copysign



## Module: cos



## Module: div



## Module: floor



## Module: impl_trait



## Module: mul



## Module: pow



## Module: round



## Module: sin



## Module: sqrt



## Module: trunc



