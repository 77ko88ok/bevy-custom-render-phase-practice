**euclid > length**

# Module: length

## Contents

**Structs**

- [`Length`](#length) - A one-dimensional distance, with value represented by `T` and unit of measurement `Unit`.

---

## euclid::length::Length

*Struct*

A one-dimensional distance, with value represented by `T` and unit of measurement `Unit`.

`T` can be any numeric type, for example a primitive type like `u64` or `f32`.

`Unit` is not used in the representation of a `Length` value. It is used only at compile time
to ensure that a `Length` stored with one unit is converted explicitly before being used in an
expression that requires a different unit.  It may be a type without values, such as an empty
enum.

You can multiply a `Length` by a [`Scale`] to convert it from one unit to
another. See the [`Scale`] docs for an example.

**Generic Parameters:**
- T
- Unit

**Tuple Struct**: `(T)`

**Methods:**

- `fn min(self: Self, other: Self) -> Self` - Returns minimum between this length and another length.
- `fn max(self: Self, other: Self) -> Self` - Returns maximum between this length and another length.
- `fn cast<NewT>(self: Self) -> Length<NewT, U>` - Cast from one numeric representation to another, preserving the units.
- `fn try_cast<NewT>(self: Self) -> Option<Length<NewT, U>>` - Fallible cast from one numeric representation to another, preserving the units.
- `fn new(x: T) -> Self` - Associate a value with a unit of measure.
- `fn get(self: Self) -> T` - Unpack the underlying value from the wrapper.
- `fn cast_unit<V>(self: Self) -> Length<T, V>` - Cast the unit
- `fn lerp(self: Self, other: Self, t: T) -> Self` - Linearly interpolate between this length and another length.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Saturating**
  - `fn saturating_add(self: Self, other: Self) -> Self`
  - `fn saturating_sub(self: Self, other: Self) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, h: & mut H)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, scale: T)`
- **Add**
  - `fn add(self: Self, other: Self) -> <Self as >::Output`
- **Mul**
  - `fn mul(self: Self, scale: Scale<T, Src, Dst>) -> <Self as >::Output`
- **AddAssign**
  - `fn add_assign(self: & mut Self, other: Self)`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, scale: T)`
- **Add**
  - `fn add(self: Self, other: &Self) -> <Self as >::Output`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **Default**
  - `fn default() -> Self`
- **Div**
  - `fn div(self: Self, scale: Scale<T, Src, Dst>) -> <Self as >::Output`
- **Div**
  - `fn div(self: Self, scale: T) -> <Self as >::Output`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **Div**
  - `fn div(self: Self, other: Length<T, Src>) -> <Self as >::Output`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **Zero**
  - `fn zero() -> Self`
- **Mul**
  - `fn mul(self: Self, scale: T) -> <Self as >::Output`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Sub**
  - `fn sub(self: Self, other: Length<T, U>) -> <Self as >::Output`
- **Neg**
  - `fn neg(self: Self) -> <Self as >::Output`



