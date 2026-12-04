**euclid > side_offsets**

# Module: side_offsets

## Contents

**Structs**

- [`SideOffsets2D`](#sideoffsets2d) - A group of 2D side offsets, which correspond to top/right/bottom/left for borders, padding,

---

## euclid::side_offsets::SideOffsets2D

*Struct*

A group of 2D side offsets, which correspond to top/right/bottom/left for borders, padding,
and margins in CSS, optionally tagged with a unit.

**Generic Parameters:**
- T
- U

**Fields:**
- `top: T`
- `right: T`
- `bottom: T`
- `left: T`

**Methods:**

- `fn new(top: T, right: T, bottom: T, left: T) -> Self` - Constructor taking a scalar for each side.
- `fn from_lengths(top: Length<T, U>, right: Length<T, U>, bottom: Length<T, U>, left: Length<T, U>) -> Self` - Constructor taking a typed Length for each side.
- `fn from_vectors_outer(min: Vector2D<T, U>, max: Vector2D<T, U>) -> Self` - Construct side offsets from min and a max vector offsets.
- `fn from_vectors_inner(min: Vector2D<T, U>, max: Vector2D<T, U>) -> Self` - Construct side offsets from min and a max vector offsets.
- `fn zero() -> Self` - Constructor, setting all sides to zero.
- `fn is_zero(self: &Self) -> bool` - Returns `true` if all side offsets are zero.
- `fn new_all_same(all: T) -> Self` - Constructor setting the same value to all sides, taking a scalar value directly.
- `fn from_length_all_same(all: Length<T, U>) -> Self` - Constructor setting the same value to all sides, taking a typed Length.
- `fn horizontal(self: &Self) -> T`
- `fn vertical(self: &Self) -> T`

**Traits:** Copy, Eq

**Trait Implementations:**

- **DivAssign**
  - `fn div_assign(self: & mut Self, other: Scale<T, U, U>)`
- **DivAssign**
  - `fn div_assign(self: & mut Self, other: T)`
- **Hash**
  - `fn hash<H>(self: &Self, h: & mut H)`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, other: Scale<T, U, U>)`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, other: T)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)`
- **Div**
  - `fn div(self: Self, scale: Scale<T, U1, U2>) -> <Self as >::Output`
- **Div**
  - `fn div(self: Self, scale: T) -> <Self as >::Output`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Neg**
  - `fn neg(self: Self) -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, other: Self)`
- **Mul**
  - `fn mul(self: Self, scale: Scale<T, U1, U2>) -> <Self as >::Output`
- **Mul**
  - `fn mul(self: Self, scale: T) -> <Self as >::Output`
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Add**
  - `fn add(self: Self, other: Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



