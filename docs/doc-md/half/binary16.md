**half > binary16**

# Module: binary16

## Contents

**Structs**

- [`f16`](#f16) - A 16-bit floating point type implementing the IEEE 754-2008 standard [`binary16`] a.k.a "half"

---

## half::binary16::f16

*Struct*

A 16-bit floating point type implementing the IEEE 754-2008 standard [`binary16`] a.k.a "half"
format.

This 16-bit floating point type is intended for efficient storage where the full range and
precision of a larger floating point value is not required.

[`binary16`]: https://en.wikipedia.org/wiki/Half-precision_floating-point_format

**Tuple Struct**: `()`

**Methods:**

- `fn from_bits(bits: u16) -> f16` - Constructs a 16-bit floating point value from the raw bits.
- `fn from_f32(value: f32) -> f16` - Constructs a 16-bit floating point value from a 32-bit floating point value.
- `fn from_f32_const(value: f32) -> f16` - Constructs a 16-bit floating point value from a 32-bit floating point value.
- `fn from_f64(value: f64) -> f16` - Constructs a 16-bit floating point value from a 64-bit floating point value.
- `fn from_f64_const(value: f64) -> f16` - Constructs a 16-bit floating point value from a 64-bit floating point value.
- `fn to_bits(self: Self) -> u16` - Converts a [`struct@f16`] into the underlying bit representation.
- `fn to_le_bytes(self: Self) -> [u8; 2]` - Returns the memory representation of the underlying bit representation as a byte array in
- `fn to_be_bytes(self: Self) -> [u8; 2]` - Returns the memory representation of the underlying bit representation as a byte array in
- `fn to_ne_bytes(self: Self) -> [u8; 2]` - Returns the memory representation of the underlying bit representation as a byte array in
- `fn from_le_bytes(bytes: [u8; 2]) -> f16` - Creates a floating point value from its representation as a byte array in little endian.
- `fn from_be_bytes(bytes: [u8; 2]) -> f16` - Creates a floating point value from its representation as a byte array in big endian.
- `fn from_ne_bytes(bytes: [u8; 2]) -> f16` - Creates a floating point value from its representation as a byte array in native endian.
- `fn to_f32(self: Self) -> f32` - Converts a [`struct@f16`] value into a `f32` value.
- `fn to_f32_const(self: Self) -> f32` - Converts a [`struct@f16`] value into a `f32` value.
- `fn to_f64(self: Self) -> f64` - Converts a [`struct@f16`] value into a `f64` value.
- `fn to_f64_const(self: Self) -> f64` - Converts a [`struct@f16`] value into a `f64` value.
- `fn is_nan(self: Self) -> bool` - Returns `true` if this value is `NaN` and `false` otherwise.
- `fn is_infinite(self: Self) -> bool` - Returns `true` if this value is ±∞ and `false`.
- `fn is_finite(self: Self) -> bool` - Returns `true` if this number is neither infinite nor `NaN`.
- `fn is_normal(self: Self) -> bool` - Returns `true` if the number is neither zero, infinite, subnormal, or `NaN`.
- `fn classify(self: Self) -> FpCategory` - Returns the floating point category of the number.
- `fn signum(self: Self) -> f16` - Returns a number that represents the sign of `self`.
- `fn is_sign_positive(self: Self) -> bool` - Returns `true` if and only if `self` has a positive sign, including `+0.0`, `NaNs` with a
- `fn is_sign_negative(self: Self) -> bool` - Returns `true` if and only if `self` has a negative sign, including `-0.0`, `NaNs` with a
- `fn copysign(self: Self, sign: f16) -> f16` - Returns a number composed of the magnitude of `self` and the sign of `sign`.
- `fn max(self: Self, other: f16) -> f16` - Returns the maximum of the two numbers.
- `fn min(self: Self, other: f16) -> f16` - Returns the minimum of the two numbers.
- `fn clamp(self: Self, min: f16, max: f16) -> f16` - Restrict a value to a certain interval unless it is NaN.
- `fn total_cmp(self: &Self, other: &Self) -> Ordering` - Returns the ordering between `self` and `other`.
- `fn serialize_as_f32<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>` - Alternate serialize adapter for serializing as a float.
- `fn serialize_as_string<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>` - Alternate serialize adapter for serializing as a string.

**Traits:** TryFromBytes, Zeroable, Immutable, KnownLayout, FromBytes, Copy, FromZeros, Pod, IntoBytes

**Trait Implementations:**

- **UpperHex**
  - `fn fmt(self: &Self, f: & mut Formatter) -> Result<(), Error>`
- **AsPrimitive**
  - `fn as_(self: Self) -> i16`
- **From**
  - `fn from(x: u8) -> f16`
- **Rem**
  - `fn rem(self: Self, rhs: Self) -> <Self as >::Output`
- **One**
  - `fn one() -> Self`
- **Octal**
  - `fn fmt(self: &Self, f: & mut Formatter) -> Result<(), Error>`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<f16, <D as >::Error>`
- **AsPrimitive**
  - `fn as_(self: Self) -> i8`
- **AsPrimitive**
  - `fn as_(self: Self) -> bf16`
- **UpperExp**
  - `fn fmt(self: &Self, f: & mut Formatter) -> Result<(), Error>`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **AsPrimitive**
  - `fn as_(self: Self) -> i64`
- **Default**
  - `fn default() -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> Result<(), Error>`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: &f16)`
- **Product**
  - `fn product<I>(iter: I) -> Self`
- **Bounded**
  - `fn min_value() -> Self`
  - `fn max_value() -> Self`
- **FromStr**
  - `fn from_str(src: &str) -> Result<f16, ParseFloatError>`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: Self)`
- **Div**
  - `fn div(self: Self, rhs: Self) -> <Self as >::Output`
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
- **Neg**
  - `fn neg(self: Self) -> <Self as >::Output`
- **Rem**
  - `fn rem(self: Self, rhs: &f16) -> <Self as >::Output`
- **Zero**
  - `fn zero() -> Self`
  - `fn is_zero(self: &Self) -> bool`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: &f16)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: Self)`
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
- **Mul**
  - `fn mul(self: Self, rhs: Self) -> <Self as >::Output`
- **AsPrimitive**
  - `fn as_(self: Self) -> f64`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Div**
  - `fn div(self: Self, rhs: &f16) -> <Self as >::Output`
- **AsPrimitive**
  - `fn as_(self: Self) -> usize`
- **AsPrimitive**
  - `fn as_(self: Self) -> u32`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: Self)`
- **AsPrimitive**
  - `fn as_(self: Self) -> u16`
- **PartialEq**
  - `fn eq(self: &Self, other: &f16) -> bool`
- **Sub**
  - `fn sub(self: Self, rhs: Self) -> <Self as >::Output`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut Formatter) -> Result<(), Error>`
- **AsPrimitive**
  - `fn as_(self: Self) -> u8`
- **From**
  - `fn from(x: i8) -> f16`
- **FromBytes**
  - `fn from_be_bytes(bytes: &<Self as >::Bytes) -> Self`
  - `fn from_le_bytes(bytes: &<Self as >::Bytes) -> Self`
  - `fn from_ne_bytes(bytes: &<Self as >::Bytes) -> Self`
- **Num**
  - `fn from_str_radix(str: &str, radix: u32) -> Result<Self, <Self as >::FromStrRadixErr>`
- **Binary**
  - `fn fmt(self: &Self, f: & mut Formatter) -> Result<(), Error>`
- **Mul**
  - `fn mul(self: Self, rhs: &f16) -> <Self as >::Output`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **AsPrimitive**
  - `fn as_(self: Self) -> u64`
- **LowerExp**
  - `fn fmt(self: &Self, f: & mut Formatter) -> Result<(), Error>`
- **Product**
  - `fn product<I>(iter: I) -> Self`
- **AsPrimitive**
  - `fn as_(self: Self) -> f16`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> Result<(), Error>`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: Self)`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, rhs: &f16)`
- **Add**
  - `fn add(self: Self, rhs: Self) -> <Self as >::Output`
- **Sub**
  - `fn sub(self: Self, rhs: &f16) -> <Self as >::Output`
- **NumCast**
  - `fn from<T>(n: T) -> Option<Self>`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: Self)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: &f16)`
- **ToBytes**
  - `fn to_be_bytes(self: &Self) -> <Self as >::Bytes`
  - `fn to_le_bytes(self: &Self) -> <Self as >::Bytes`
  - `fn to_ne_bytes(self: &Self) -> <Self as >::Bytes`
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
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Add**
  - `fn add(self: Self, rhs: &f16) -> <Self as >::Output`
- **AsPrimitive**
  - `fn as_(self: Self) -> f32`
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
  - `fn as_(self: Self) -> isize`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &f16) -> Option<Ordering>`
  - `fn lt(self: &Self, other: &f16) -> bool`
  - `fn le(self: &Self, other: &f16) -> bool`
  - `fn gt(self: &Self, other: &f16) -> bool`
  - `fn ge(self: &Self, other: &f16) -> bool`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: &f16)`
- **AsPrimitive**
  - `fn as_(self: Self) -> i32`
- **Signed**
  - `fn abs(self: &Self) -> Self`
  - `fn abs_sub(self: &Self, other: &Self) -> Self`
  - `fn signum(self: &Self) -> Self`
  - `fn is_positive(self: &Self) -> bool`
  - `fn is_negative(self: &Self) -> bool`



