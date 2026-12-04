**font_types > point**

# Module: point

## Contents

**Structs**

- [`Point`](#point) - Two dimensional point with a generic coordinate type.

---

## font_types::point::Point

*Struct*

Two dimensional point with a generic coordinate type.

**Generic Parameters:**
- T

**Fields:**
- `x: T` - X coordinate.
- `y: T` - Y coordinate.

**Methods:**

- `fn new(x: T, y: T) -> Self` - Creates a new point with the given x and y coordinates.
- `fn broadcast(xy: T) -> Self` - Creates a new point from a single value assigned to both coordinates.
- `fn map<U, impl FnMut(T) -> U>(self: Self, f: impl Trait) -> Point<U>` - Maps `Point<T>` to `Point<U>` by applying a function to each coordinate.

**Traits:** Copy, NoUninit, Eq, AnyBitPattern, Zeroable

**Trait Implementations:**

- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: Self)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: Self)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Mul**
  - `fn mul(self: Self, rhs: Self) -> <Self as >::Output`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: Self)`
- **Default**
  - `fn default() -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: T) -> <Self as >::Output`
- **Sub**
  - `fn sub(self: Self, rhs: Self) -> <Self as >::Output`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: T)`
- **Add**
  - `fn add(self: Self, rhs: Self) -> <Self as >::Output`
- **Neg**
  - `fn neg(self: Self) -> <Self as >::Output`
- **DivAssign**
  - `fn div_assign(self: & mut Self, rhs: Self)`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: T)`
- **Div**
  - `fn div(self: Self, rhs: Self) -> <Self as >::Output`
- **Div**
  - `fn div(self: Self, rhs: T) -> <Self as >::Output`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



