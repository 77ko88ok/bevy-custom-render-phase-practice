**glam > f32 > sse2 > mat2 > Mat2**

# Module: f32::sse2::mat2::Mat2

## Contents

**Functions**

- [`col_mut`](#col_mut) - Returns a mutable reference to the matrix column for the given `index`.
- [`from_cols`](#from_cols) - Creates a 2x2 matrix from two column vectors.
- [`from_cols_array`](#from_cols_array) - Creates a 2x2 matrix from a `[f32; 4]` array stored in column major order.
- [`from_cols_slice`](#from_cols_slice) - Creates a 2x2 matrix from the first 4 values in `slice`.
- [`from_rows`](#from_rows) - Creates a 2x2 matrix from two row vectors.
- [`from_rows_array`](#from_rows_array) - Creates a 2x2 matrix from a `[f32; 4]` array stored in row major order.
- [`from_rows_slice`](#from_rows_slice) - Creates a 2x2 matrix from the first 4 values in `slice`, stored in row
- [`inverse_or_zero`](#inverse_or_zero) - Returns the inverse of `self` or `Mat2::ZERO` if the matrix is not
- [`row`](#row) - Returns the matrix row for the given `index`.
- [`set_row`](#set_row) - Sets the matrix row for the given `index`.
- [`to_cols_array`](#to_cols_array) - Creates a `[f32; 4]` array storing data in column major order.
- [`to_rows_array`](#to_rows_array) - Creates a `[f32; 4]` array storing data in row major order.
- [`try_inverse`](#try_inverse) - Returns the inverse of `self` or `None` if the matrix is not invertible, or if

---

## glam::f32::sse2::mat2::Mat2::col_mut

*Function*

Returns a mutable reference to the matrix column for the given `index`.

# Panics

Panics if `index` is greater than 1.

```rust
fn col_mut(self: & mut Self, index: usize) -> & mut Vec2
```



## glam::f32::sse2::mat2::Mat2::from_cols

*Function*

Creates a 2x2 matrix from two column vectors.

See also [`Self::from_rows`] when the data is in row major order.

```rust
fn from_cols(x_axis: Vec2, y_axis: Vec2) -> Self
```



## glam::f32::sse2::mat2::Mat2::from_cols_array

*Function*

Creates a 2x2 matrix from a `[f32; 4]` array stored in column major order.

If the data is in row major order use [`Self::from_rows_array`] instead.

```rust
fn from_cols_array(m: &[f32; 4]) -> Self
```



## glam::f32::sse2::mat2::Mat2::from_cols_slice

*Function*

Creates a 2x2 matrix from the first 4 values in `slice`.

See also [`Self::from_rows_slice`] when the slice is in row major order.

# Panics

Panics if `slice` is less than 4 elements long.

```rust
fn from_cols_slice(slice: &[f32]) -> Self
```



## glam::f32::sse2::mat2::Mat2::from_rows

*Function*

Creates a 2x2 matrix from two row vectors.

Matrices are stored in column major order, so the given rows are permuted into
the matrix layout. Use [`Self::from_cols`] instead when the data is already in
column major order.

```rust
fn from_rows(row0: Vec2, row1: Vec2) -> Self
```



## glam::f32::sse2::mat2::Mat2::from_rows_array

*Function*

Creates a 2x2 matrix from a `[f32; 4]` array stored in row major order.

Matrices are stored in column major order, so the array is permuted into the
matrix layout. Use [`Self::from_cols_array`] instead when the data is already in
column major order.

```rust
fn from_rows_array(m: &[f32; 4]) -> Self
```



## glam::f32::sse2::mat2::Mat2::from_rows_slice

*Function*

Creates a 2x2 matrix from the first 4 values in `slice`, stored in row
major order.

Matrices are stored in column major order, so the slice is permuted into the
matrix layout. Use [`Self::from_cols_slice`] instead when the slice is already in
column major order.

# Panics

Panics if `slice` is less than 4 elements long.

```rust
fn from_rows_slice(slice: &[f32]) -> Self
```



## glam::f32::sse2::mat2::Mat2::inverse_or_zero

*Function*

Returns the inverse of `self` or `Mat2::ZERO` if the matrix is not
invertible, or if the inverse is not finite.

```rust
fn inverse_or_zero(self: &Self) -> Self
```



## glam::f32::sse2::mat2::Mat2::row

*Function*

Returns the matrix row for the given `index`.

See also [`Self::set_row`] when you need to change the row.

# Panics

Panics if `index` is greater than 1.

```rust
fn row(self: &Self, index: usize) -> Vec2
```



## glam::f32::sse2::mat2::Mat2::set_row

*Function*

Sets the matrix row for the given `index`.

Matrices are stored in column major order, so the row is spread across all
2 columns and writing it touches every column. Use [`Self::col_mut`]
instead when you can work with columns. See also [`Self::row`].

# Panics

Panics if `index` is greater than 1.

```rust
fn set_row(self: & mut Self, index: usize, row: Vec2)
```



## glam::f32::sse2::mat2::Mat2::to_cols_array

*Function*

Creates a `[f32; 4]` array storing data in column major order.

If you require the data in row major order use [`Self::to_rows_array`] instead.

```rust
fn to_cols_array(self: &Self) -> [f32; 4]
```



## glam::f32::sse2::mat2::Mat2::to_rows_array

*Function*

Creates a `[f32; 4]` array storing data in row major order.

Matrices are stored in column major order, so the array is permuted out of the
column major storage. Use [`Self::to_cols_array`] instead when you want data in
column major order.

```rust
fn to_rows_array(self: &Self) -> [f32; 4]
```



## glam::f32::sse2::mat2::Mat2::try_inverse

*Function*

Returns the inverse of `self` or `None` if the matrix is not invertible, or if
the inverse is not finite.

```rust
fn try_inverse(self: &Self) -> Option<Self>
```



