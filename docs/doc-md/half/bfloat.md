**half > bfloat**

# Module: bfloat

## Contents

**Structs**

- [`bf16`](#bf16) - A 16-bit floating point type implementing the [`bfloat16`] format.

---

## half::bfloat::bf16

*Struct*

A 16-bit floating point type implementing the [`bfloat16`] format.

The [`bfloat16`] floating point format is a truncated 16-bit version of the IEEE 754 standard
`binary32`, a.k.a [`f32`]. [`struct@bf16`] has approximately the same dynamic range as [`f32`] by
having a lower precision than [`struct@f16`][crate::f16]. While [`struct@f16`][crate::f16] has a precision of
11 bits, [`struct@bf16`] has a precision of only 8 bits.

[`bfloat16`]: https://en.wikipedia.org/wiki/Bfloat16_floating-point_format

**Tuple Struct**: `()`

**Methods:**

- `fn from_bits(bits: u16) -> bf16` - Constructs a [`struct@bf16`] value from the raw bits.
- `fn from_f32(value: f32) -> bf16` - Constructs a [`struct@bf16`] value from a 32-bit floating point value.
- `fn from_f32_const(value: f32) -> bf16` - Constructs a [`struct@bf16`] value from a 32-bit floating point value.
- `fn from_f64(value: f64) -> bf16` - Constructs a [`struct@bf16`] value from a 64-bit floating point value.
- `fn from_f64_const(value: f64) -> bf16` - Constructs a [`struct@bf16`] value from a 64-bit floating point value.
- `fn to_bits(self: Self) -> u16` - Converts a [`struct@bf16`] into the underlying bit representation.
- `fn to_le_bytes(self: Self) -> [u8; 2]` - Returns the memory representation of the underlying bit representation as a byte array in
- `fn to_be_bytes(self: Self) -> [u8; 2]` - Returns the memory representation of the underlying bit representation as a byte array in
- `fn to_ne_bytes(self: Self) -> [u8; 2]` - Returns the memory representation of the underlying bit representation as a byte array in
- `fn from_le_bytes(bytes: [u8; 2]) -> bf16` - Creates a floating point value from its representation as a byte array in little endian.
- `fn from_be_bytes(bytes: [u8; 2]) -> bf16` - Creates a floating point value from its representation as a byte array in big endian.
- `fn from_ne_bytes(bytes: [u8; 2]) -> bf16` - Creates a floating point value from its representation as a byte array in native endian.
- `fn to_f32(self: Self) -> f32` - Converts a [`struct@bf16`] value into an [`f32`] value.
- `fn to_f32_const(self: Self) -> f32` - Converts a [`struct@bf16`] value into an [`f32`] value.
- `fn to_f64(self: Self) -> f64` - Converts a [`struct@bf16`] value into an [`f64`] value.
- `fn to_f64_const(self: Self) -> f64` - Converts a [`struct@bf16`] value into an [`f64`] value.
- `fn is_nan(self: Self) -> bool` - Returns `true` if this value is NaN and `false` otherwise.
- `fn is_infinite(self: Self) -> bool` - Returns `true` if this value is ±∞ and `false` otherwise.
- `fn is_finite(self: Self) -> bool` - Returns `true` if this number is neither infinite nor NaN.
- `fn is_normal(self: Self) -> bool` - Returns `true` if the number is neither zero, infinite, subnormal, or NaN.
- `fn classify(self: Self) -> FpCategory` - Returns the floating point category of the number.
- `fn signum(self: Self) -> bf16` - Returns a number that represents the sign of `self`.
- `fn is_sign_positive(self: Self) -> bool` - Returns `true` if and only if `self` has a positive sign, including +0.0, NaNs with a
- `fn is_sign_negative(self: Self) -> bool` - Returns `true` if and only if `self` has a negative sign, including −0.0, NaNs with a
- `fn copysign(self: Self, sign: bf16) -> bf16` - Returns a number composed of the magnitude of `self` and the sign of `sign`.
- `fn max(self: Self, other: bf16) -> bf16` - Returns the maximum of the two numbers.
- `fn min(self: Self, other: bf16) -> bf16` - Returns the minimum of the two numbers.
- `fn clamp(self: Self, min: bf16, max: bf16) -> bf16` - Restrict a value to a certain interval unless it is NaN.
- `fn total_cmp(self: &Self, other: &Self) -> Ordering` - Returns the ordering between `self` and `other`.
- `fn serialize_as_f32<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>` - Alternate serialize adapter for serializing as a float.
- `fn serialize_as_string<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>` - Alternate serialize adapter for serializing as a string.

**Traits:** Copy, Zeroable, FromBytes, TryFromBytes, IntoBytes, Pod, KnownLayout, Immutable, FromZeros

**Trait Implementations:**

- **Div**
  - `fn div(self: Self, rhs: &bf16) -> <Self as >::Output`
- **AsPrimitive**
  - `fn as_(self: Self) -> i8`
- **LowerExp**
  - `fn fmt(self: &Self, f: & mut Formatter) -> Result<(), Error>`
- **ToBytes**
  - `fn to_be_bytes(self: &Self) -> <Self as >::Bytes`
  - `fn to_le_bytes(self: &Self) -> <Self as >::Bytes`
  - `fn to_ne_bytes(self: &Self) -> <Self as >::Bytes`
- **AsPrimitive**
  - `fn as_(self: Self) -> i64`
- **Float**
  - `fn nan() -> Self`
  - `fn infinity() -> Self`
  - `fn neg_infinity() -> Self`
  - `fn neg_zero() -> Self`
  - `fn min_value() -> Self`
  - `fn min_positive_value() -> Self`
  - `fn epsilon() -> Self`
  - `fn max_value() -> Self`
  - `fn is_nan(self: Self) -> bool`
  - `fn is_infinite(self: Self) -> bool`
  - `fn is_finite(self: Self) -> bool`
  - `fn is_normal(self: Self) -> bool`
  - `fn classify(self: Self) -> FpCategory`
  - `fn floor(self: Self) -> Self`
  - `fn ceil(self: Self) -> Self`
  - `fn round(self: Self) -> Self`
  - `fn trunc(self: Self) -> Self`
  - `fn fract(self: Self) -> Self`
  - `fn abs(self: Self) -> Self`
  - `fn signum(self: Self) -> Self`
  - `fn is_sign_positive(self: Self) -> bool`
  - `fn is_sign_negative(self: Self) -> bool`
  - `fn mul_add(self: Self, a: Self, b: Self) -> Self`
  - `fn recip(self: Self) -> Self`
  - `fn powi(self: Self, n: i32) -> Self`
  - `fn powf(self: Self, n: Self) -> Self`
  - `fn sqrt(self: Self) -> Self`
  - `fn exp(self: Self) -> Self`
  - `fn exp2(self: Self) -> Self`
  - `fn ln(self: Self) -> Self`
  - `fn log(self: Self, base: Self) -> Self`
  - `fn log2(self: Self) -> Self`
  - `fn log10(self: Self) -> Self`
  - `fn to_degrees(self: Self) -> Self`
  - `fn to_radians(self: Self) -> Self`
  - `fn max(self: Self, other: Self) -> Self`
  - `fn min(self: Self, other: Self) -> Self`
  - `fn abs_sub(self: Self, other: Self) -> Self`
  - `fn cbrt(self: Self) -> Self`
  - `fn hypot(self: Self, other: Self) -> Self`
  - `fn sin(self: Self) -> Self`
  - `fn cos(self: Self) -> Self`
  - `fn tan(self: Self) -> Self`
  - `fn asin(self: Self) -> Self`
  - `fn acos(self: Self) -> Self`
  - `fn atan(self: Self) -> Self`
  - `fn atan2(self: Self, other: Self) -> Self`
  - `fn sin_cos(self: Self) -> (Self, Self)`
  - `fn exp_m1(self: Self) -> Self`
  - `fn ln_1p(self: Self) -> Self`
  - `fn sinh(self: Self) -> Self`
  - `fn cosh(self: Self) -> Self`
  - `fn tanh(self: Self) -> Self`
  - `fn asinh(self: Self) -> Self`
  - `fn acosh(self: Self) -> Self`
  - `fn atanh(self: Self) -> Self`
  - `fn integer_decode(self: Self) -> (u64, i16, i8)`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: Self)`
- **Bounded**
  - `fn min_value() -> Self`
  - `fn max_value() -> Self`
- **Sub**
  - `fn sub(self: Self, rhs: Self) -> <Self as >::Output`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut Formatter) -> Result<(), Error>`
- **FloatConst**
  - `fn E() -> Self`
  - `fn FRAC_1_PI() -> Self`
  - `fn FRAC_1_SQRT_2() -> Self`
  - `fn FRAC_2_PI() -> Self`
  - `fn FRAC_2_SQRT_PI() -> Self`
  - `fn FRAC_PI_2() -> Self`
  - `fn FRAC_PI_3() -> Self`
  - `fn FRAC_PI_4() -> Self`
  - `fn FRAC_PI_6() -> Self`
  - `fn FRAC_PI_8() -> Self`
  - `fn LN_10() -> Self`
  - `fn LN_2() -> Self`
  - `fn LOG10_E() -> Self`
  - `fn LOG2_E() -> Self`
  - `fn PI() -> Self`
  - `fn SQRT_2() -> Self`
  - `fn LOG10_2() -> Self`
  - `fn LOG2_10() -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Mul**
  - `fn mul(self: Self, rhs: &bf16) -> <Self as >::Output`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **UpperExp**
  - `fn fmt(self: &Self, f: & mut Formatter) -> Result<(), Error>`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: Self)`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: &bf16)`
- **Zero**
  - `fn zero() -> Self`
  - `fn is_zero(self: &Self) -> bool`
- **Add**
  - `fn add(self: Self, rhs: Self) -> <Self as >::Output`
- **One**
  - `fn one() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> Result<(), Error>`
- **Sub**
  - `fn sub(self: Self, rhs: &bf16) -> <Self as >::Output`
- **Default**
  - `fn default() -> Self`
- **AsPrimitive**
  - `fn as_(self: Self) -> f64`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **AsPrimitive**
  - `fn as_(self: Self) -> usize`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: Self)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: &bf16)`
- **FloatCore**
  - `fn infinity() -> Self`
  - `fn neg_infinity() -> Self`
  - `fn nan() -> Self`
  - `fn neg_zero() -> Self`
  - `fn min_value() -> Self`
  - `fn min_positive_value() -> Self`
  - `fn epsilon() -> Self`
  - `fn max_value() -> Self`
  - `fn is_nan(self: Self) -> bool`
  - `fn is_infinite(self: Self) -> bool`
  - `fn is_finite(self: Self) -> bool`
  - `fn is_normal(self: Self) -> bool`
  - `fn classify(self: Self) -> FpCategory`
  - `fn floor(self: Self) -> Self`
  - `fn ceil(self: Self) -> Self`
  - `fn round(self: Self) -> Self`
  - `fn trunc(self: Self) -> Self`
  - `fn fract(self: Self) -> Self`
  - `fn abs(self: Self) -> Self`
  - `fn signum(self: Self) -> Self`
  - `fn is_sign_positive(self: Self) -> bool`
  - `fn is_sign_negative(self: Self) -> bool`
  - `fn min(self: Self, other: Self) -> Self`
  - `fn max(self: Self, other: Self) -> Self`
  - `fn recip(self: Self) -> Self`
  - `fn powi(self: Self, exp: i32) -> Self`
  - `fn to_degrees(self: Self) -> Self`
  - `fn to_radians(self: Self) -> Self`
  - `fn integer_decode(self: Self) -> (u64, i16, i8)`
- **AsPrimitive**
  - `fn as_(self: Self) -> u32`
- **AsPrimitive**
  - `fn as_(self: Self) -> u16`
- **Binary**
  - `fn fmt(self: &Self, f: & mut Formatter) -> Result<(), Error>`
- **FromBytes**
  - `fn from_be_bytes(bytes: &<Self as >::Bytes) -> Self`
  - `fn from_le_bytes(bytes: &<Self as >::Bytes) -> Self`
  - `fn from_ne_bytes(bytes: &<Self as >::Bytes) -> Self`
- **Product**
  - `fn product<I>(iter: I) -> Self`
- **NumCast**
  - `fn from<T>(n: T) -> Option<Self>`
- **PartialEq**
  - `fn eq(self: &Self, other: &bf16) -> bool`
- **Add**
  - `fn add(self: Self, rhs: &bf16) -> <Self as >::Output`
- **AsPrimitive**
  - `fn as_(self: Self) -> u8`
- **From**
  - `fn from(x: i8) -> bf16`
- **AsPrimitive**
  - `fn as_(self: Self) -> u64`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> Result<(), Error>`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: &bf16)`
- **AsPrimitive**
  - `fn as_(self: Self) -> bf16`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<bf16, <D as >::Error>`
- **FromStr**
  - `fn from_str(src: &str) -> Result<bf16, ParseFloatError>`
- **Rem**
  - `fn rem(self: Self, rhs: Self) -> <Self as >::Output`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &bf16) -> Option<Ordering>`
  - `fn lt(self: &Self, other: &bf16) -> bool`
  - `fn le(self: &Self, other: &bf16) -> bool`
  - `fn gt(self: &Self, other: &bf16) -> bool`
  - `fn ge(self: &Self, other: &bf16) -> bool`
- **Octal**
  - `fn fmt(self: &Self, f: & mut Formatter) -> Result<(), Error>`
- **Product**
  - `fn product<I>(iter: I) -> Self`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: &bf16)`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: Self)`
- **Div**
  - `fn div(self: Self, rhs: Self) -> <Self as >::Output`
- **Num**
  - `fn from_str_radix(str: &str, radix: u32) -> Result<Self, <Self as >::FromStrRadixErr>`
- **AsPrimitive**
  - `fn as_(self: Self) -> f16`
- **Neg**
  - `fn neg(self: Self) -> <Self as >::Output`
- **Rem**
  - `fn rem(self: Self, rhs: &bf16) -> <Self as >::Output`
- **FromPrimitive**
  - `fn from_i64(n: i64) -> Option<Self>`
  - `fn from_u64(n: u64) -> Option<Self>`
  - `fn from_i8(n: i8) -> Option<Self>`
  - `fn from_u8(n: u8) -> Option<Self>`
  - `fn from_i16(n: i16) -> Option<Self>`
  - `fn from_u16(n: u16) -> Option<Self>`
  - `fn from_i32(n: i32) -> Option<Self>`
  - `fn from_u32(n: u32) -> Option<Self>`
  - `fn from_f32(n: f32) -> Option<Self>`
  - `fn from_f64(n: f64) -> Option<Self>`
- **AsPrimitive**
  - `fn as_(self: Self) -> f32`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: &bf16)`
- **AsPrimitive**
  - `fn as_(self: Self) -> isize`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut Formatter) -> Result<(), Error>`
- **Signed**
  - `fn abs(self: &Self) -> Self`
  - `fn abs_sub(self: &Self, other: &Self) -> Self`
  - `fn signum(self: &Self) -> Self`
  - `fn is_positive(self: &Self) -> bool`
  - `fn is_negative(self: &Self) -> bool`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: Self)`
- **AsPrimitive**
  - `fn as_(self: Self) -> i32`
- **Mul**
  - `fn mul(self: Self, rhs: Self) -> <Self as >::Output`
- **ToPrimitive**
  - `fn to_i64(self: &Self) -> Option<i64>`
  - `fn to_u64(self: &Self) -> Option<u64>`
  - `fn to_i8(self: &Self) -> Option<i8>`
  - `fn to_u8(self: &Self) -> Option<u8>`
  - `fn to_i16(self: &Self) -> Option<i16>`
  - `fn to_u16(self: &Self) -> Option<u16>`
  - `fn to_i32(self: &Self) -> Option<i32>`
  - `fn to_u32(self: &Self) -> Option<u32>`
  - `fn to_f32(self: &Self) -> Option<f32>`
  - `fn to_f64(self: &Self) -> Option<f64>`
- **AsPrimitive**
  - `fn as_(self: Self) -> i16`
- **From**
  - `fn from(x: u8) -> bf16`



