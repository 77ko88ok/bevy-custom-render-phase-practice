**euclid > scale**

# Module: scale

## Contents

**Structs**

- [`Scale`](#scale) - A scaling factor between two different units of measurement.

---

## euclid::scale::Scale

*Struct*

A scaling factor between two different units of measurement.

This is effectively a type-safe float, intended to be used in combination with other types like
`length::Length` to enforce conversion between systems of measurement at compile time.

`Src` and `Dst` represent the units before and after multiplying a value by a `Scale`. They
may be types without values, such as empty enums.  For example:

```rust
use euclid::Scale;
use euclid::Length;
enum Mm {};
enum Inch {};

let mm_per_inch: Scale<f32, Inch, Mm> = Scale::new(25.4);

let one_foot: Length<f32, Inch> = Length::new(12.0);
let one_foot_in_mm: Length<f32, Mm> = one_foot * mm_per_inch;
```

**Generic Parameters:**
- T
- Src
- Dst

**Tuple Struct**: `(T)`

**Methods:**

- `fn min(self: Self, other: Self) -> Self`
- `fn max(self: Self, other: Self) -> Self`
- `fn clamp(self: Self, start: Self, end: Self) -> Self` - Returns the point each component of which clamped by corresponding
- `fn cast<NewT>(self: Self) -> Scale<NewT, Src, Dst>` - Cast from one numeric representation to another, preserving the units.
- `fn try_cast<NewT>(self: Self) -> Option<Scale<NewT, Src, Dst>>` - Fallible cast from one numeric representation to another, preserving the units.
- `fn new(x: T) -> Self`
- `fn identity() -> Self` - Creates an identity scale (1.0).
- `fn transform_point(self: Self, point: Point2D<T, Src>) -> Point2D<<T as >::Output, Dst>` - Returns the given point transformed by this scale.
- `fn transform_point3d(self: Self, point: Point3D<T, Src>) -> Point3D<<T as >::Output, Dst>` - Returns the given point transformed by this scale.
- `fn transform_vector(self: Self, vec: Vector2D<T, Src>) -> Vector2D<<T as >::Output, Dst>` - Returns the given vector transformed by this scale.
- `fn transform_size(self: Self, size: Size2D<T, Src>) -> Size2D<<T as >::Output, Dst>` - Returns the given size transformed by this scale.
- `fn transform_rect(self: Self, rect: &Rect<T, Src>) -> Rect<<T as >::Output, Dst>` - Returns the given rect transformed by this scale.
- `fn transform_box2d(self: Self, b: &Box2D<T, Src>) -> Box2D<<T as >::Output, Dst>` - Returns the given box transformed by this scale.
- `fn transform_box3d(self: Self, b: &Box3D<T, Src>) -> Box3D<<T as >::Output, Dst>` - Returns the given box transformed by this scale.
- `fn is_identity(self: Self) -> bool` - Returns `true` if this scale has no effect.
- `fn get(self: Self) -> T` - Returns the underlying scalar scale factor.
- `fn inverse(self: Self) -> Scale<<T as >::Output, Dst, Src>` - The inverse Scale (1.0 / self).
- `fn with_source<NewSrc>(self: Self) -> Scale<T, NewSrc, Dst>` - Returns the same transform with a different source unit.
- `fn with_destination<NewDst>(self: Self) -> Scale<T, Src, NewDst>` - Returns the same transform with a different destination unit.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **One**
  - `fn one() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Scale<T, Src, Dst>) -> bool`
- **Mul**
  - `fn mul(self: Self, other: Scale<T, B, C>) -> <Self as >::Output`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **Add**
  - `fn add(self: Self, other: Scale<T, Src, Dst>) -> <Self as >::Output`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **Sub**
  - `fn sub(self: Self, other: Scale<T, Src, Dst>) -> <Self as >::Output`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Scale<T, Src, Dst>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



