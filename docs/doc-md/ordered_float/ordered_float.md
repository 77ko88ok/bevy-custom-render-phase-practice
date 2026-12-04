**ordered_float**

# Module: ordered_float

## Contents

**Structs**

- [`FloatIsNan`](#floatisnan) - An error indicating an attempt to construct NotNan from a NaN
- [`NotNan`](#notnan) - A wrapper around floats providing an implementation of `Eq`, `Ord` and `Hash`.
- [`OrderedFloat`](#orderedfloat) - A wrapper around floats providing implementations of `Eq`, `Ord`, and `Hash`.

**Enums**

- [`ParseNotNanError`](#parsenotnanerror) - An error indicating a parse error from a string for `NotNan`.

**Traits**

- [`PrimitiveFloat`](#primitivefloat) - The built-in floating point types `f32` and `f64`.

---

## ordered_float::FloatIsNan

*Struct*

An error indicating an attempt to construct NotNan from a NaN

**Unit Struct**

**Traits:** Eq, Copy

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## ordered_float::NotNan

*Struct*

A wrapper around floats providing an implementation of `Eq`, `Ord` and `Hash`.

A NaN value cannot be stored in this type.

```
use ordered_float::NotNan;

let mut v = [NotNan::new(2.0).unwrap(), NotNan::new(1.0).unwrap()];
v.sort();
assert_eq!(v, [1.0, 2.0]);
```

Because `NotNan` implements `Ord` and `Eq`, it can be used as a key in a `HashSet`,
`HashMap`, `BTreeMap`, or `BTreeSet` (unlike the primitive `f32` or `f64` types):

```
# use ordered_float::NotNan;
# use std::collections::HashSet;
let mut s: HashSet<NotNan<f32>> = HashSet::new();
let key = NotNan::new(1.0).unwrap();
s.insert(key);
assert!(s.contains(&key));
```

`-0.0` and `+0.0` are still considered equal. This different sign may show up in printing,
or when dividing by zero (the sign of the zero becomes the sign of the resulting infinity).
Therefore, `NotNan` may be unsuitable for use as a key in interning and memoization
applications which require equal results from equal inputs, unless signed zeros make no
difference or are canonicalized before insertion.

Arithmetic on NotNan values will panic if it produces a NaN value:

```should_panic
# use ordered_float::NotNan;
let a = NotNan::new(std::f32::INFINITY).unwrap();
let b = NotNan::new(std::f32::NEG_INFINITY).unwrap();

// This will panic:
let c = a + b;
```

# Representation

`NotNan` has `#[repr(transparent)]`, so it is sound to use
[transmute](core::mem::transmute) or pointer casts to convert between any type `T` and
`NotNan<T>`, as long as this does not create a NaN value.
However, consider using [`bytemuck`] as a safe alternative if possible.

[`bytemuck`]: https://docs.rs/bytemuck/1/

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Methods:**

- `fn as_f32(self: Self) -> NotNan<f32>` - Converts this [`NotNan`]`<`[`f64`]`>` to a [`NotNan`]`<`[`f32`]`>` while giving up on
- `fn into_inner(self: Self) -> T` - Get the value out.
- `fn new_unchecked(val: T) -> Self` - Create a `NotNan` value from a value that is guaranteed to not be NaN
- `fn unchecked_new(val: T) -> Self` - Create a `NotNan` value from a value that is guaranteed to not be NaN
- `fn new(val: T) -> Result<Self, FloatIsNan>` - Create a `NotNan` value.

**Traits:** Eq, Copy

**Trait Implementations:**

- **NumCast**
  - `fn from<F>(n: F) -> Option<Self>`
- **From**
  - `fn from(source: i16) -> Self`
- **Add**
  - `fn add(self: Self, other: Self) -> Self`
- **Mul**
  - `fn mul(self: Self, other: Self) -> Self`
- **Rem**
  - `fn rem(self: Self, other: Self) -> Self`
- **AsPrimitive**
  - `fn as_(self: Self) -> NotNan<f32>`
- **AsPrimitive**
  - `fn as_(self: Self) -> u64`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **TryFrom**
  - `fn try_from(v: f64) -> Result<Self, <Self as >::Error>`
- **AsPrimitive**
  - `fn as_(self: Self) -> NotNan<f32>`
- **AsPrimitive**
  - `fn as_(self: Self) -> u16`
- **Hash**
  - `fn hash<H>(self: &Self, hasher: & mut H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Num**
  - `fn from_str_radix(src: &str, radix: u32) -> Result<Self, <Self as >::FromStrRadixErr>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **AsPrimitive**
  - `fn as_(self: Self) -> f32`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Sub**
  - `fn sub(self: Self, other: T) -> <Self as >::Output`
- **AsPrimitive**
  - `fn as_(self: Self) -> i64`
- **Borrow**
  - `fn borrow(self: &Self) -> &f64`
- **AsPrimitive**
  - `fn as_(self: Self) -> i16`
- **Add**
  - `fn add(self: Self, other: &T) -> <Self as >::Output`
- **Mul**
  - `fn mul(self: Self, other: &T) -> <Self as >::Output`
- **Rem**
  - `fn rem(self: Self, other: &T) -> <Self as >::Output`
- **FromPrimitive**
  - `fn from_i64(n: i64) -> Option<Self>`
  - `fn from_u64(n: u64) -> Option<Self>`
  - `fn from_isize(n: isize) -> Option<Self>`
  - `fn from_i8(n: i8) -> Option<Self>`
  - `fn from_i16(n: i16) -> Option<Self>`
  - `fn from_i32(n: i32) -> Option<Self>`
  - `fn from_usize(n: usize) -> Option<Self>`
  - `fn from_u8(n: u8) -> Option<Self>`
  - `fn from_u16(n: u16) -> Option<Self>`
  - `fn from_u32(n: u32) -> Option<Self>`
  - `fn from_f32(n: f32) -> Option<Self>`
  - `fn from_f64(n: f64) -> Option<Self>`
- **AsRef**
  - `fn as_ref(self: &Self) -> &T`
- **AsPrimitive**
  - `fn as_(self: Self) -> usize`
- **AddAssign**
  - `fn add_assign(self: & mut Self, other: &Self)`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, other: &Self)`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, other: &Self)`
- **AsPrimitive**
  - `fn as_(self: Self) -> u32`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, other: Self)`
- **From**
  - `fn from(v: NotNan<f32>) -> NotNan<f64>`
- **AsPrimitive**
  - `fn as_(self: Self) -> u8`
- **Product**
  - `fn product<I>(iter: I) -> Self`
- **From**
  - `fn from(source: u8) -> Self`
- **AsPrimitive**
  - `fn as_(self: Self) -> f32`
- **Mul**
  - `fn mul(self: Self, other: T) -> <Self as >::Output`
- **From**
  - `fn from(source: i8) -> Self`
- **AsPrimitive**
  - `fn as_(self: Self) -> i64`
- **One**
  - `fn one() -> Self`
- **From**
  - `fn from(source: u16) -> Self`
- **Add**
  - `fn add(self: Self, other: &Self) -> <Self as >::Output`
- **Mul**
  - `fn mul(self: Self, other: &Self) -> <Self as >::Output`
- **Rem**
  - `fn rem(self: Self, other: &Self) -> <Self as >::Output`
- **AsPrimitive**
  - `fn as_(self: Self) -> i16`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **From**
  - `fn from(source: i32) -> Self`
- **AsPrimitive**
  - `fn as_(self: Self) -> NotNan<f64>`
- **AsPrimitive**
  - `fn as_(self: Self) -> usize`
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self`
- **Div**
  - `fn div(self: Self, other: Self) -> Self`
- **Neg**
  - `fn neg(self: Self) -> Self`
- **Signed**
  - `fn abs(self: &Self) -> Self`
  - `fn abs_sub(self: &Self, other: &Self) -> Self`
  - `fn signum(self: &Self) -> Self`
  - `fn is_positive(self: &Self) -> bool`
  - `fn is_negative(self: &Self) -> bool`
- **From**
  - `fn from(source: i8) -> Self`
- **AsPrimitive**
  - `fn as_(self: Self) -> NotNan<f64>`
- **AsPrimitive**
  - `fn as_(self: Self) -> u32`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Div**
  - `fn div(self: Self, other: T) -> <Self as >::Output`
- **AsPrimitive**
  - `fn as_(self: Self) -> u8`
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
- **FromStr**
  - `fn from_str(src: &str) -> Result<Self, <Self as >::Err>` - Convert a &str to `NotNan`. Returns an error if the string fails to parse,
- **AsPrimitive**
  - `fn as_(self: Self) -> f64`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Bounded**
  - `fn min_value() -> Self`
  - `fn max_value() -> Self`
- **AsPrimitive**
  - `fn as_(self: Self) -> isize`
- **Ord**
  - `fn cmp(self: &Self, other: &NotNan<T>) -> Ordering`
- **AsPrimitive**
  - `fn as_(self: Self) -> i32`
- **Borrow**
  - `fn borrow(self: &Self) -> &f32`
- **Sub**
  - `fn sub(self: Self, other: &T) -> <Self as >::Output`
- **Div**
  - `fn div(self: Self, other: &T) -> <Self as >::Output`
- **AsPrimitive**
  - `fn as_(self: Self) -> i8`
- **PartialEq**
  - `fn eq(self: &Self, other: &T) -> bool`
- **AsPrimitive**
  - `fn as_(self: Self) -> u64`
- **Rem**
  - `fn rem(self: Self, other: T) -> <Self as >::Output`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: &Self)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, other: &Self)`
- **AddAssign**
  - `fn add_assign(self: & mut Self, other: Self)`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, other: Self)`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, other: Self)`
- **AsPrimitive**
  - `fn as_(self: Self) -> u16`
- **TryFrom**
  - `fn try_from(v: f32) -> Result<Self, <Self as >::Error>`
- **From**
  - `fn from(source: u16) -> Self`
- **ToPrimitive**
  - `fn to_i64(self: &Self) -> Option<i64>`
  - `fn to_u64(self: &Self) -> Option<u64>`
  - `fn to_isize(self: &Self) -> Option<isize>`
  - `fn to_i8(self: &Self) -> Option<i8>`
  - `fn to_i16(self: &Self) -> Option<i16>`
  - `fn to_i32(self: &Self) -> Option<i32>`
  - `fn to_usize(self: &Self) -> Option<usize>`
  - `fn to_u8(self: &Self) -> Option<u8>`
  - `fn to_u16(self: &Self) -> Option<u16>`
  - `fn to_u32(self: &Self) -> Option<u32>`
  - `fn to_f32(self: &Self) -> Option<f32>`
  - `fn to_f64(self: &Self) -> Option<f64>`
- **AsPrimitive**
  - `fn as_(self: Self) -> f64`
- **Product**
  - `fn product<I>(iter: I) -> Self`
- **From**
  - `fn from(source: i16) -> Self`
- **AsPrimitive**
  - `fn as_(self: Self) -> isize`
- **From**
  - `fn from(source: u32) -> Self`
- **AsPrimitive**
  - `fn as_(self: Self) -> i32`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **Sub**
  - `fn sub(self: Self, other: &Self) -> <Self as >::Output`
- **Div**
  - `fn div(self: Self, other: &Self) -> <Self as >::Output`
- **Zero**
  - `fn zero() -> Self`
  - `fn is_zero(self: &Self) -> bool`
- **From**
  - `fn from(source: u8) -> Self`
- **AsPrimitive**
  - `fn as_(self: Self) -> i8`
- **Add**
  - `fn add(self: Self, other: T) -> <Self as >::Output`



## ordered_float::OrderedFloat

*Struct*

A wrapper around floats providing implementations of `Eq`, `Ord`, and `Hash`.

NaN is sorted as *greater* than all other values and *equal*
to itself, in contradiction with the IEEE standard.

```
use ordered_float::OrderedFloat;
use std::f32::NAN;

let mut v = [OrderedFloat(NAN), OrderedFloat(2.0), OrderedFloat(1.0)];
v.sort();
assert_eq!(v, [OrderedFloat(1.0), OrderedFloat(2.0), OrderedFloat(NAN)]);
```

Because `OrderedFloat` implements `Ord` and `Eq`, it can be used as a key in a `HashSet`,
`HashMap`, `BTreeMap`, or `BTreeSet` (unlike the primitive `f32` or `f64` types):

```
# use ordered_float::OrderedFloat;
# use std::collections::HashSet;
# use std::f32::NAN;
let mut s: HashSet<OrderedFloat<f32>> = HashSet::new();
s.insert(OrderedFloat(NAN));
assert!(s.contains(&OrderedFloat(NAN)));
```

Some non-identical values are still considered equal by the [`PartialEq`] implementation,
and will therefore also be considered equal by maps, sets, and the `==` operator:

* `-0.0` and `+0.0` are considered equal.
  This different sign may show up in printing, or when dividing by zero (the sign of the zero
  becomes the sign of the resulting infinity).
* All NaN values are considered equal, even though they may have different
  [bits](https://doc.rust-lang.org/std/primitive.f64.html#method.to_bits), and therefore
  different [sign](https://doc.rust-lang.org/std/primitive.f64.html#method.is_sign_positive),
  signaling/quiet status, and NaN payload bits.
   
Therefore, `OrderedFloat` may be unsuitable for use as a key in interning and memoization
applications which require equal results from equal inputs, unless these cases make no
difference or are canonicalized before insertion.

# Representation

`OrderedFloat` has `#[repr(transparent)]` and permits any value, so it is sound to use
[transmute](core::mem::transmute) or pointer casts to convert between any type `T` and
`OrderedFloat<T>`.
However, consider using [`bytemuck`] as a safe alternative if possible.

[`bytemuck`]: https://docs.rs/bytemuck/1/

**Generic Parameters:**
- T

**Tuple Struct**: `(T)`

**Methods:**

- `fn into_inner(self: Self) -> T` - Get the value out.

**Traits:** Eq, Copy

**Trait Implementations:**

- **UpperExp**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **AsPrimitive**
  - `fn as_(self: Self) -> u8`
- **Add**
  - `fn add(self: Self, other: T) -> <Self as >::Output`
- **From**
  - `fn from(val: u32) -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, other: &'a Self)`
- **AsPrimitive**
  - `fn as_(self: Self) -> f32`
- **Div**
  - `fn div(self: Self, other: T) -> <Self as >::Output`
- **AsPrimitive**
  - `fn as_(self: Self) -> OrderedFloat<f32>`
- **From**
  - `fn from(val: u8) -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, other: &'a T)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, other: &'a Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **AsPrimitive**
  - `fn as_(self: Self) -> i64`
- **From**
  - `fn from(val: i16) -> Self`
- **DivAssign**
  - `fn div_assign(self: & mut Self, other: &'a T)`
- **PartialEq**
  - `fn eq(self: &Self, other: &T) -> bool`
- **AsPrimitive**
  - `fn as_(self: Self) -> i16`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Sub**
  - `fn sub(self: Self, other: &'a Self) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(val: bool) -> Self`
- **AsPrimitive**
  - `fn as_(self: Self) -> usize`
- **Rem**
  - `fn rem(self: Self, other: &'a Self) -> <Self as >::Output`
- **From**
  - `fn from(val: T) -> Self`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
  - `fn lt(self: &Self, other: &Self) -> bool`
  - `fn le(self: &Self, other: &Self) -> bool`
  - `fn gt(self: &Self, other: &Self) -> bool`
  - `fn ge(self: &Self, other: &Self) -> bool`
- **AsPrimitive**
  - `fn as_(self: Self) -> u32`
- **Neg**
  - `fn neg(self: Self) -> <Self as >::Output`
- **Add**
  - `fn add(self: Self, other: &'a T) -> <Self as >::Output`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)`
- **AsPrimitive**
  - `fn as_(self: Self) -> OrderedFloat<f64>`
- **AsPrimitive**
  - `fn as_(self: Self) -> u8`
- **Sub**
  - `fn sub(self: Self, other: Self) -> <Self as >::Output`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>` - Convert a &str to `OrderedFloat`. Returns an error if the string fails to parse.
- **ToPrimitive**
  - `fn to_i64(self: &Self) -> Option<i64>`
  - `fn to_u64(self: &Self) -> Option<u64>`
  - `fn to_isize(self: &Self) -> Option<isize>`
  - `fn to_i8(self: &Self) -> Option<i8>`
  - `fn to_i16(self: &Self) -> Option<i16>`
  - `fn to_i32(self: &Self) -> Option<i32>`
  - `fn to_usize(self: &Self) -> Option<usize>`
  - `fn to_u8(self: &Self) -> Option<u8>`
  - `fn to_u16(self: &Self) -> Option<u16>`
  - `fn to_u32(self: &Self) -> Option<u32>`
  - `fn to_f32(self: &Self) -> Option<f32>`
  - `fn to_f64(self: &Self) -> Option<f64>`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: T)`
- **Div**
  - `fn div(self: Self, other: &'a T) -> <Self as >::Output`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, other: Self)`
- **AsPrimitive**
  - `fn as_(self: Self) -> OrderedFloat<f64>`
- **AsPrimitive**
  - `fn as_(self: Self) -> f64`
- **Rem**
  - `fn rem(self: Self, other: Self) -> <Self as >::Output`
- **Bounded**
  - `fn min_value() -> Self`
  - `fn max_value() -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, other: T)`
- **AsPrimitive**
  - `fn as_(self: Self) -> isize`
- **Signed**
  - `fn abs(self: &Self) -> Self`
  - `fn abs_sub(self: &Self, other: &Self) -> Self`
  - `fn signum(self: &Self) -> Self`
  - `fn is_positive(self: &Self) -> bool`
  - `fn is_negative(self: &Self) -> bool`
- **AsRef**
  - `fn as_ref(self: &Self) -> &T`
- **AsPrimitive**
  - `fn as_(self: Self) -> i32`
- **Mul**
  - `fn mul(self: Self, other: T) -> <Self as >::Output`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, other: &'a Self)`
- **AsPrimitive**
  - `fn as_(self: Self) -> i8`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **From**
  - `fn from(v: OrderedFloat<f32>) -> OrderedFloat<f64>`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, other: &'a T)`
- **AsPrimitive**
  - `fn as_(self: Self) -> u64`
- **Add**
  - `fn add(self: Self, other: &'a Self) -> <Self as >::Output`
- **From**
  - `fn from(val: u8) -> Self`
- **AsPrimitive**
  - `fn as_(self: Self) -> u16`
- **Hash**
  - `fn hash<H>(self: &Self, hasher: & mut H)`
- **Div**
  - `fn div(self: Self, other: &'a Self) -> <Self as >::Output`
- **From**
  - `fn from(val: i8) -> Self`
- **AsPrimitive**
  - `fn as_(self: Self) -> f64`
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
- **From**
  - `fn from(val: u16) -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, other: Self)`
- **AsPrimitive**
  - `fn as_(self: Self) -> isize`
- **Add**
  - `fn add(self: Self, other: Self) -> <Self as >::Output`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut T`
- **From**
  - `fn from(val: i32) -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, other: T)`
- **Mul**
  - `fn mul(self: Self, other: &'a T) -> <Self as >::Output`
- **DivAssign**
  - `fn div_assign(self: & mut Self, other: Self)`
- **AsPrimitive**
  - `fn as_(self: Self) -> i32`
- **Div**
  - `fn div(self: Self, other: Self) -> <Self as >::Output`
- **From**
  - `fn from(val: i8) -> Self`
- **DivAssign**
  - `fn div_assign(self: & mut Self, other: T)`
- **PartialEq**
  - `fn eq(self: &Self, other: &OrderedFloat<T>) -> bool`
- **AsPrimitive**
  - `fn as_(self: Self) -> i8`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Zero**
  - `fn zero() -> Self`
  - `fn is_zero(self: &Self) -> bool`
- **From**
  - `fn from(val: bool) -> Self`
- **Product**
  - `fn product<I>(iter: I) -> Self`
- **AsPrimitive**
  - `fn as_(self: Self) -> u64`
- **Sub**
  - `fn sub(self: Self, other: T) -> <Self as >::Output`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: &'a Self)`
- **AsPrimitive**
  - `fn as_(self: Self) -> u16`
- **FloatCore**
  - `fn nan() -> Self`
  - `fn infinity() -> Self`
  - `fn neg_infinity() -> Self`
  - `fn neg_zero() -> Self`
  - `fn min_value() -> Self`
  - `fn min_positive_value() -> Self`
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
  - `fn recip(self: Self) -> Self`
  - `fn powi(self: Self, n: i32) -> Self`
  - `fn integer_decode(self: Self) -> (u64, i16, i8)`
  - `fn epsilon() -> Self`
  - `fn to_degrees(self: Self) -> Self`
  - `fn to_radians(self: Self) -> Self`
- **Rem**
  - `fn rem(self: Self, other: T) -> <Self as >::Output`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: &'a T)`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, other: &'a Self)`
- **AsPrimitive**
  - `fn as_(self: Self) -> OrderedFloat<f32>`
- **LowerExp**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **RemAssign**
  - `fn rem_assign(self: & mut Self, other: &'a T)`
- **AsPrimitive**
  - `fn as_(self: Self) -> f32`
- **Mul**
  - `fn mul(self: Self, other: &'a Self) -> <Self as >::Output`
- **NumCast**
  - `fn from<F>(n: F) -> Option<Self>`
- **AsPrimitive**
  - `fn as_(self: Self) -> i64`
- **One**
  - `fn one() -> Self`
- **AsPrimitive**
  - `fn as_(self: Self) -> i16`
- **Product**
  - `fn product<I>(iter: I) -> Self`
- **FromPrimitive**
  - `fn from_i64(n: i64) -> Option<Self>`
  - `fn from_u64(n: u64) -> Option<Self>`
  - `fn from_isize(n: isize) -> Option<Self>`
  - `fn from_i8(n: i8) -> Option<Self>`
  - `fn from_i16(n: i16) -> Option<Self>`
  - `fn from_i32(n: i32) -> Option<Self>`
  - `fn from_usize(n: usize) -> Option<Self>`
  - `fn from_u8(n: u8) -> Option<Self>`
  - `fn from_u16(n: u16) -> Option<Self>`
  - `fn from_u32(n: u32) -> Option<Self>`
  - `fn from_f32(n: f32) -> Option<Self>`
  - `fn from_f64(n: f64) -> Option<Self>`
- **Sub**
  - `fn sub(self: Self, other: &'a T) -> <Self as >::Output`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, other: Self)`
- **Default**
  - `fn default() -> Self`
- **AsPrimitive**
  - `fn as_(self: Self) -> usize`
- **Mul**
  - `fn mul(self: Self, other: Self) -> <Self as >::Output`
- **From**
  - `fn from(val: u16) -> Self`
- **Num**
  - `fn from_str_radix(str: &str, radix: u32) -> Result<Self, <Self as >::FromStrRadixErr>`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, other: T)`
- **Rem**
  - `fn rem(self: Self, other: &'a T) -> <Self as >::Output`
- **AsPrimitive**
  - `fn as_(self: Self) -> u32`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **From**
  - `fn from(val: i16) -> Self`



## ordered_float::ParseNotNanError

*Enum*

An error indicating a parse error from a string for `NotNan`.

**Generic Parameters:**
- E

**Variants:**
- `ParseFloatError(E)` - A plain parse error from the underlying float type.
- `IsNaN` - The parsed float value resulted in a NaN.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## ordered_float::PrimitiveFloat

*Trait*

The built-in floating point types `f32` and `f64`.

This is a "sealed" trait that cannot be implemented for any other types.



