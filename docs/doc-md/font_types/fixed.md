**font_types > fixed**

# Module: fixed

## Contents

**Structs**

- [`F26Dot6`](#f26dot6) - 32-bit signed fixed point number with 6 bits of fraction.
- [`F2Dot14`](#f2dot14) - 16-bit signed fixed point number with 14 bits of fraction.
- [`F48Dot16`](#f48dot16) - 64-bit signed fixed point number with 16 bits of fraction.
- [`F4Dot12`](#f4dot12) - 16-bit signed fixed point number with 12 bits of fraction.
- [`F6Dot10`](#f6dot10) - 16-bit signed fixed point number with 10 bits of fraction.
- [`Fixed`](#fixed) - 32-bit signed fixed point number with 16 bits of fraction.

---

## font_types::fixed::F26Dot6

*Struct*

32-bit signed fixed point number with 6 bits of fraction.

**Tuple Struct**: `()`

**Methods:**

- `fn from_i32(i: i32) -> Self` - Creates a 26.6 fixed point value from a 32 bit integer.
- `fn to_i32(self: Self) -> i32` - Converts a 26.6 fixed point value to a 32 bit integer, rounding off
- `fn to_f32(self: Self) -> f32` - Converts a 26.6 fixed point value to a single precision floating
- `fn from_bits(bits: i32) -> Self` - Creates a new fixed point value from the underlying bit representation.
- `fn to_bits(self: Self) -> i32` - Returns the underlying bit representation of the value.
- `fn round(self: Self) -> Self` - Returns the nearest integer value.
- `fn abs(self: Self) -> Self` - Returns the absolute value of the number.
- `fn floor(self: Self) -> Self` - Returns the largest integer less than or equal to the number.
- `fn fract(self: Self) -> Self` - Returns the fractional part of the number.
- `fn wrapping_add(self: Self, other: Self) -> Self` - Wrapping addition.
- `fn saturating_add(self: Self, other: Self) -> Self` - Saturating addition.
- `fn checked_add(self: Self, other: Self) -> Option<Self>` - Checked addition.
- `fn wrapping_sub(self: Self, other: Self) -> Self` - Wrapping substitution.
- `fn saturating_sub(self: Self, other: Self) -> Self` - Saturating substitution.
- `fn to_be_bytes(self: Self) -> [u8; 4]` - The representation of this number as a big-endian byte array.
- `fn from_f64(x: f64) -> Self` - Creates a fixed point value from a f64.
- `fn to_f64(self: Self) -> f64` - Returns the value as an f64.

**Traits:** AnyBitPattern, Copy, Eq, Zeroable, NoUninit

**Trait Implementations:**

- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: Self)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Neg**
  - `fn neg(self: Self) -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, other: Self)`
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Add**
  - `fn add(self: Self, other: Self) -> Self`
- **Mul**
  - `fn mul(self: Self, other: Self) -> <Self as >::Output`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: Self)`
- **Div**
  - `fn div(self: Self, other: Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## font_types::fixed::F2Dot14

*Struct*

16-bit signed fixed point number with 14 bits of fraction.

**Tuple Struct**: `()`

**Methods:**

- `fn from_bits(bits: i16) -> Self` - Creates a new fixed point value from the underlying bit representation.
- `fn to_bits(self: Self) -> i16` - Returns the underlying bit representation of the value.
- `fn round(self: Self) -> Self` - Returns the nearest integer value.
- `fn abs(self: Self) -> Self` - Returns the absolute value of the number.
- `fn floor(self: Self) -> Self` - Returns the largest integer less than or equal to the number.
- `fn fract(self: Self) -> Self` - Returns the fractional part of the number.
- `fn wrapping_add(self: Self, other: Self) -> Self` - Wrapping addition.
- `fn saturating_add(self: Self, other: Self) -> Self` - Saturating addition.
- `fn checked_add(self: Self, other: Self) -> Option<Self>` - Checked addition.
- `fn wrapping_sub(self: Self, other: Self) -> Self` - Wrapping substitution.
- `fn saturating_sub(self: Self, other: Self) -> Self` - Saturating substitution.
- `fn to_be_bytes(self: Self) -> [u8; 2]` - The representation of this number as a big-endian byte array.
- `fn apply_delta(self: Self, delta: F48Dot16) -> f32` - Applies an item variation delta, returning the varied value as a
- `fn to_fixed(self: Self) -> Fixed` - Converts a 2.14 to 16.16 fixed point value.
- `fn from_f32(x: f32) -> Self` - Creates a fixed point value from a f32.
- `fn to_f32(self: Self) -> f32` - Returns the value as an f32.
- `fn from_f64(x: f64) -> Self` - Creates a fixed point value from a f64.
- `fn to_f64(self: Self) -> f64` - Returns the value as an f64.

**Traits:** Copy, AnyBitPattern, Eq, NoUninit, Zeroable

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Add**
  - `fn add(self: Self, other: Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **AddAssign**
  - `fn add_assign(self: & mut Self, other: Self)`
- **Neg**
  - `fn neg(self: Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Scalar**
  - `fn to_raw(self: Self) -> [u8; 2]`
  - `fn from_raw(raw: [u8; 2]) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## font_types::fixed::F48Dot16

*Struct*

64-bit signed fixed point number with 16 bits of fraction.

**Tuple Struct**: `()`

**Methods:**

- `fn from_i64(i: i64) -> Self` - Creates a 48.16 fixed point value from a 64 bit integer.
- `fn from_i32(i: i32) -> Self` - Creates a 48.16 fixed point value from a 32 bit integer.
- `fn to_i64(self: Self) -> i64` - Converts a 48.16 fixed point value to a 64 bit integer, rounding off
- `fn to_i32(self: Self) -> i32` - Converts a 48.16 fixed point value to a 32 bit integer, rounding off
- `fn to_f32(self: Self) -> f32` - Converts a 48.16 fixed point value to a single precision floating
- `fn to_fixed(self: Self) -> Fixed` - Converts a 48.16 to a 16.16 fixed point value.
- `fn from_bits(bits: i64) -> Self` - Creates a new fixed point value from the underlying bit representation.
- `fn to_bits(self: Self) -> i64` - Returns the underlying bit representation of the value.
- `fn round(self: Self) -> Self` - Returns the nearest integer value.
- `fn abs(self: Self) -> Self` - Returns the absolute value of the number.
- `fn floor(self: Self) -> Self` - Returns the largest integer less than or equal to the number.
- `fn fract(self: Self) -> Self` - Returns the fractional part of the number.
- `fn wrapping_add(self: Self, other: Self) -> Self` - Wrapping addition.
- `fn saturating_add(self: Self, other: Self) -> Self` - Saturating addition.
- `fn checked_add(self: Self, other: Self) -> Option<Self>` - Checked addition.
- `fn wrapping_sub(self: Self, other: Self) -> Self` - Wrapping substitution.
- `fn saturating_sub(self: Self, other: Self) -> Self` - Saturating substitution.
- `fn to_be_bytes(self: Self) -> [u8; 8]` - The representation of this number as a big-endian byte array.
- `fn from_f64(x: f64) -> Self` - Creates a fixed point value from a f64.
- `fn to_f64(self: Self) -> f64` - Returns the value as an f64.

**Traits:** AnyBitPattern, Copy, Eq, Zeroable, NoUninit

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Neg**
  - `fn neg(self: Self) -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, other: Self)`
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Add**
  - `fn add(self: Self, other: Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## font_types::fixed::F4Dot12

*Struct*

16-bit signed fixed point number with 12 bits of fraction.

**Tuple Struct**: `()`

**Methods:**

- `fn from_bits(bits: i16) -> Self` - Creates a new fixed point value from the underlying bit representation.
- `fn to_bits(self: Self) -> i16` - Returns the underlying bit representation of the value.
- `fn round(self: Self) -> Self` - Returns the nearest integer value.
- `fn abs(self: Self) -> Self` - Returns the absolute value of the number.
- `fn floor(self: Self) -> Self` - Returns the largest integer less than or equal to the number.
- `fn fract(self: Self) -> Self` - Returns the fractional part of the number.
- `fn wrapping_add(self: Self, other: Self) -> Self` - Wrapping addition.
- `fn saturating_add(self: Self, other: Self) -> Self` - Saturating addition.
- `fn checked_add(self: Self, other: Self) -> Option<Self>` - Checked addition.
- `fn wrapping_sub(self: Self, other: Self) -> Self` - Wrapping substitution.
- `fn saturating_sub(self: Self, other: Self) -> Self` - Saturating substitution.
- `fn to_be_bytes(self: Self) -> [u8; 2]` - The representation of this number as a big-endian byte array.
- `fn from_f32(x: f32) -> Self` - Creates a fixed point value from a f32.
- `fn to_f32(self: Self) -> f32` - Returns the value as an f32.
- `fn from_f64(x: f64) -> Self` - Creates a fixed point value from a f64.
- `fn to_f64(self: Self) -> f64` - Returns the value as an f64.

**Traits:** Eq, Zeroable, NoUninit, AnyBitPattern, Copy

**Trait Implementations:**

- **Sub**
  - `fn sub(self: Self, other: Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Add**
  - `fn add(self: Self, other: Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)`
- **Scalar**
  - `fn to_raw(self: Self) -> [u8; 2]`
  - `fn from_raw(raw: [u8; 2]) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Neg**
  - `fn neg(self: Self) -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, other: Self)`



## font_types::fixed::F6Dot10

*Struct*

16-bit signed fixed point number with 10 bits of fraction.

**Tuple Struct**: `()`

**Methods:**

- `fn from_bits(bits: i16) -> Self` - Creates a new fixed point value from the underlying bit representation.
- `fn to_bits(self: Self) -> i16` - Returns the underlying bit representation of the value.
- `fn round(self: Self) -> Self` - Returns the nearest integer value.
- `fn abs(self: Self) -> Self` - Returns the absolute value of the number.
- `fn floor(self: Self) -> Self` - Returns the largest integer less than or equal to the number.
- `fn fract(self: Self) -> Self` - Returns the fractional part of the number.
- `fn wrapping_add(self: Self, other: Self) -> Self` - Wrapping addition.
- `fn saturating_add(self: Self, other: Self) -> Self` - Saturating addition.
- `fn checked_add(self: Self, other: Self) -> Option<Self>` - Checked addition.
- `fn wrapping_sub(self: Self, other: Self) -> Self` - Wrapping substitution.
- `fn saturating_sub(self: Self, other: Self) -> Self` - Saturating substitution.
- `fn to_be_bytes(self: Self) -> [u8; 2]` - The representation of this number as a big-endian byte array.
- `fn from_f32(x: f32) -> Self` - Creates a fixed point value from a f32.
- `fn to_f32(self: Self) -> f32` - Returns the value as an f32.
- `fn from_f64(x: f64) -> Self` - Creates a fixed point value from a f64.
- `fn to_f64(self: Self) -> f64` - Returns the value as an f64.

**Traits:** Copy, Eq, Zeroable, NoUninit, AnyBitPattern

**Trait Implementations:**

- **Scalar**
  - `fn to_raw(self: Self) -> [u8; 2]`
  - `fn from_raw(raw: [u8; 2]) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Neg**
  - `fn neg(self: Self) -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, other: Self)`
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Add**
  - `fn add(self: Self, other: Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)`



## font_types::fixed::Fixed

*Struct*

32-bit signed fixed point number with 16 bits of fraction.

**Tuple Struct**: `()`

**Methods:**

- `fn mul_div(self: &Self, a: Self, b: Self) -> Self` - Multiplies `self` by `a` and divides the product by `b`.
- `fn from_bits(bits: i32) -> Self` - Creates a new fixed point value from the underlying bit representation.
- `fn to_bits(self: Self) -> i32` - Returns the underlying bit representation of the value.
- `fn round(self: Self) -> Self` - Returns the nearest integer value.
- `fn abs(self: Self) -> Self` - Returns the absolute value of the number.
- `fn floor(self: Self) -> Self` - Returns the largest integer less than or equal to the number.
- `fn fract(self: Self) -> Self` - Returns the fractional part of the number.
- `fn wrapping_add(self: Self, other: Self) -> Self` - Wrapping addition.
- `fn saturating_add(self: Self, other: Self) -> Self` - Saturating addition.
- `fn checked_add(self: Self, other: Self) -> Option<Self>` - Checked addition.
- `fn wrapping_sub(self: Self, other: Self) -> Self` - Wrapping substitution.
- `fn saturating_sub(self: Self, other: Self) -> Self` - Saturating substitution.
- `fn to_be_bytes(self: Self) -> [u8; 4]` - The representation of this number as a big-endian byte array.
- `fn from_f64(x: f64) -> Self` - Creates a fixed point value from a f64.
- `fn to_f64(self: Self) -> f64` - Returns the value as an f64.
- `fn from_i32(i: i32) -> Self` - Creates a 16.16 fixed point value from a 32 bit integer.
- `fn to_i32(self: Self) -> i32` - Converts a 16.16 fixed point value to a 32 bit integer, rounding off
- `fn to_f26dot6(self: Self) -> F26Dot6` - Converts a 16.16 to 26.6 fixed point value.
- `fn to_f2dot14(self: Self) -> F2Dot14` - Converts a 16.16 to 2.14 fixed point value.
- `fn to_f32(self: Self) -> f32` - Converts a 16.16 fixed point value to a single precision floating
- `fn to_f48dot16(self: Self) -> F48Dot16` - Converts a 16.16 to a 48.16 fixed point value.
- `fn apply_delta(self: Self, delta: F48Dot16) -> f32` - Applies an item variation delta, returning the varied value as a
- `fn mul_i32(self: Self, value: i32) -> F48Dot16` - Multiplies by a 32 bit integer, producing the product as a 48.16

**Traits:** Eq, Zeroable, NoUninit, AnyBitPattern, Copy, MatrixElement

**Trait Implementations:**

- **Add**
  - `fn add(self: Self, other: Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: Self)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: Self)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)`
- **From**
  - `fn from(value: i32) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Neg**
  - `fn neg(self: Self) -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, other: Self)`
- **Mul**
  - `fn mul(self: Self, other: Self) -> <Self as >::Output`
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self`
- **Div**
  - `fn div(self: Self, other: Self) -> Self`
- **Scalar**
  - `fn to_raw(self: Self) -> [u8; 4]`
  - `fn from_raw(raw: [u8; 4]) -> Self`
- **Default**
  - `fn default() -> Self`



