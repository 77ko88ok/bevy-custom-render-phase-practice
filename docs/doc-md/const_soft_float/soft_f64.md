**const_soft_float > soft_f64**

# Module: soft_f64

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

- [`SoftF64`](#softf64)

---

## const_soft_float::soft_f64::SoftF64

*Struct*

**Tuple Struct**: `(f64)`

**Methods:**

- `fn from_f64(a: f64) -> Self`
- `fn to_f64(self: Self) -> f64`
- `fn from_bits(a: u64) -> Self`
- `fn to_bits(self: Self) -> u64`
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

- **Sub**
  - `fn sub(self: Self, rhs: Self) -> <Self as >::Output`
- **Default**
  - `fn default() -> Self`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: Self)`
- **Add**
  - `fn add(self: Self, rhs: Self) -> <Self as >::Output`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: Self)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Div**
  - `fn div(self: Self, rhs: Self) -> <Self as >::Output`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Mul**
  - `fn mul(self: Self, rhs: Self) -> <Self as >::Output`
- **From**
  - `fn from(value: f64) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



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



