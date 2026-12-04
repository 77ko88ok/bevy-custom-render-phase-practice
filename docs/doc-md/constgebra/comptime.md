**constgebra > comptime**

# Module: comptime

## Contents

**Structs**

- [`CMatrix`](#cmatrix) - A `const` matrix type, with dimensions checked at compile time

**Enums**

- [`Operation`](#operation) - Used with `CMatrix::apply_each` to specify an operation, as `const` function

**Type Aliases**

- [`CVector`](#cvector) - A helper type to construct row vectors. `CMatrix` is used

---

## constgebra::comptime::CMatrix

*Struct*

A `const` matrix type, with dimensions checked at compile time
for all operations.

**Generic Parameters:**
- const R
- const C

**Tuple Struct**: `()`

**Methods:**

- `fn new(vals: [[f64; C]; R]) -> Self` - Create a `CMatrix` from a 2D array of `f64`.
- `fn new_from_soft(vals: [[Sf64; C]; R]) -> Self` - Equivalent to `CMatrix::new` using `const_soft_float::SoftF64`
- `fn zero() -> Self` - Create a `CMatrix` filled with zeroes.
- `fn identity() -> Self` - Create an identity `CMatrix`.
- `fn finish(self: Self) -> [[f64; C]; R]` - Converts a `CMatrix` back into a two-dimensional array.
- `fn finish_soft(self: Self) -> [[Sf64; C]; R]` - `CMatrix::finish`, but returns `const_soft_float::SoftF64`
- `fn mul<const OC>(self: Self, rhs: CMatrix<C, OC>) -> CMatrix<R, OC>` - Multiply two `CMatrix` and return the result. Columns
- `fn add(self: Self, rhs: Self) -> Self` - Add two `CMatrix` and return the result.
- `fn sub(self: Self, rhs: Self) -> Self` - Subtract two `CMatrix` and return the result.
- `fn apply_each(self: Self, op: Operation) -> Self` - Apply an operation to each member of the matrix separately. Especially
- `fn transpose(self: Self) -> CMatrix<C, R>` - Return the transpose of a `CMatrix`.
- `fn givens_l(self: Self, m: usize, a: Sf64, b: Sf64) -> Self`
- `fn givens_r(self: Self, m: usize, a: Sf64, b: Sf64) -> Self`
- `fn svd(self: Self, epsilon: f64) -> CMatrix<C, R>` - Singular Value Decomposition
- `fn pinv(self: Self, epsilon: f64) -> CMatrix<C, R>`
- `fn new_vector(vals: [f64; N]) -> CVector<N>` - Special case of `CMatrix::new` for constructing a CVector
- `fn new_vector_from_soft(vals: [Sf64; N]) -> Self`
- `fn dot(self: Self, other: Self) -> f64` - Dot product of two `CVector` of the same size.
- `fn finish_vector(self: Self) -> [f64; N]` - Special case of `CMatrix::finish` for use with a CVector,
- `fn finish_vector_soft(self: Self) -> [Sf64; N]` - `CVector::finish_vector`, but returns soft floats

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## constgebra::comptime::CVector

*Type Alias*: `CMatrix<1, N>`

A helper type to construct row vectors. `CMatrix` is used
internally, but makes working with 1-dimensional data less verbose.
```
# use constgebra::CVector;
const ARRAY: [f64; 2] = [4.0, 7.0];

const ROW_VECTOR: CVector::<2> = CVector::new_vector(ARRAY);
const RESULT: [f64; 2] = ROW_VECTOR.finish_vector();

assert_eq!(ARRAY, RESULT)
```



## constgebra::comptime::Operation

*Enum*

Used with `CMatrix::apply_each` to specify an operation, as `const` function
pointers and closures are not yet stable

**Variants:**
- `Mul(f64)`
- `Div(f64)`
- `Sqrt`



