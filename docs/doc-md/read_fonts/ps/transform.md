**read_fonts > ps > transform**

# Module: ps::transform

## Contents

**Structs**

- [`ScaledFontMatrix`](#scaledfontmatrix) - An affine matrix with a scaling factor.
- [`Transform`](#transform) - Combination of a matrix and optional scale.

**Functions**

- [`combine_scaled`](#combine_scaled) - Simple fixed point matrix multiplication with a scaling factor.

**Type Aliases**

- [`FontMatrix`](#fontmatrix) - A fixed point font matrix.

---

## read_fonts::ps::transform::FontMatrix

*Type Alias*: `types::Matrix<types::Fixed>`

A fixed point font matrix.



## read_fonts::ps::transform::ScaledFontMatrix

*Struct*

An affine matrix with a scaling factor.

**Fields:**
- `matrix: FontMatrix` - The matrix.
- `scale: i32` - The dynamic scale factor used when parsing this matrix.

**Methods:**

- `fn normalize(self: &Self) -> Self` - Compute a new font matrix and UPEM scale factor where the Y scale of

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## read_fonts::ps::transform::Transform

*Struct*

Combination of a matrix and optional scale.

**Fields:**
- `matrix: FontMatrix` - Affine font matrix.
- `scale: Option<types::Fixed>` - Fixed point scale factor.

**Methods:**

- `fn compute_scale(ppem: f32, upem: i32) -> Fixed` - Computes a scale factor for the given ppem and upem values.
- `fn transform_h_metric(self: &Self, metric: Fixed) -> Fixed` - Applies the transform to a horizontal metric such as an advance

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## read_fonts::ps::transform::combine_scaled

*Function*

Simple fixed point matrix multiplication with a scaling factor.

Note: this transforms the translation component of `b` by the upper 2x2 of
`a`. This matches the offset transform FreeType uses when concatenating
the matrices from the top and font dicts.

```rust
fn combine_scaled(a: &FontMatrix, b: &FontMatrix, scale: i32) -> FontMatrix
```



