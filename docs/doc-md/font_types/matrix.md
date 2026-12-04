**font_types > matrix**

# Module: matrix

## Contents

**Structs**

- [`Matrix`](#matrix) - A transformation matrix.

**Traits**

- [`MatrixElement`](#matrixelement) - Trait for types that can be used as matrix elements.

---

## font_types::matrix::Matrix

*Struct*

A transformation matrix.

This is a column-major 3x2 affine matrix with the following
representation:

```none
| xx xy dx |
| yx yy dy |
```
with the basis vectors `(xx, yx)`, `(xy, yy)` and the translation
`(dx, dy)`.

Transformation of the point `(x, y)` is applied as follows:
```none
x' = xx * x + xy * y + dx
y' = yx * x + yy * y + dy
```

Our matrices are typically considered to be _right-handed_, meaning that
positive angles apply counter-clockwise rotations and the rotation matrix
for angle a is:
```none
| cos(a) -sin(a) 0 |
| sin(a)  cos(a) 0 |
```

Matrix multiplication chains transforms in _right to left_ order meaning
that for `C = A * B`, matrix `C` will apply `B` and then `A`.

**Generic Parameters:**
- T

**Fields:**
- `xx: T`
- `yx: T`
- `xy: T`
- `yy: T`
- `dx: T`
- `dy: T`

**Methods:**

- `fn from_elements(elements: [T; 6]) -> Self` - Creates a new matrix from an array of elements in the order
- `fn elements(self: &Self) -> [T; 6]` - Returns the elements as an array in the order
- `fn map<U, impl FnMut(T) -> U>(self: Self, f: impl Trait) -> Matrix<U>` - Maps `Matrix<T>` to `Matrix<U>` by applying a function to each element.
- `fn transform(self: &Self, x: T, y: T) -> (T, T)` - Applies the matrix to the given coordinates.

**Traits:** Zeroable, Copy, Eq, AnyBitPattern

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: Self) -> <Self as >::Output`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Mul**
  - `fn mul(self: Self, rhs: Point<T>) -> <Self as >::Output`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: Self)`



## font_types::matrix::MatrixElement

*Trait*

Trait for types that can be used as matrix elements.

**Methods:**

- `ZERO`
- `ONE`



