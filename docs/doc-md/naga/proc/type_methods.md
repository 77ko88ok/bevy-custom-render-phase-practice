**naga > proc > type_methods**

# Module: proc::type_methods

## Contents

**Functions**

- [`concrete_int_scalars`](#concrete_int_scalars) - Produce all concrete integer [`ir::Scalar`]s.
- [`min_max_float_representable_by`](#min_max_float_representable_by) - Returns a tuple of [`crate::Literal`]s representing the minimum and maximum
- [`vector_size_str`](#vector_size_str) - Helper function that returns the string corresponding to the [`VectorSize`](crate::VectorSize)
- [`vector_sizes`](#vector_sizes) - Produce all vector sizes.

---

## naga::proc::type_methods::concrete_int_scalars

*Function*

Produce all concrete integer [`ir::Scalar`]s.

Note that `I32` and `U32` must come first; this represents conversion rank
in overload resolution.

```rust
fn concrete_int_scalars() -> impl Trait
```



## naga::proc::type_methods::min_max_float_representable_by

*Function*

Returns a tuple of [`crate::Literal`]s representing the minimum and maximum
float values exactly representable by the provided float and integer types.
Panics if `float` is not one of `F16`, `F32`, or `F64`, or `int` is
not one of `I16`, `U16`, `I32`, `U32`, `I64`, or `U64`.

```rust
fn min_max_float_representable_by(float: crate::Scalar, int: crate::Scalar) -> (crate::Literal, crate::Literal)
```



## naga::proc::type_methods::vector_size_str

*Function*

Helper function that returns the string corresponding to the [`VectorSize`](crate::VectorSize)

```rust
fn vector_size_str(size: crate::VectorSize) -> &'static str
```



## naga::proc::type_methods::vector_sizes

*Function*

Produce all vector sizes.

```rust
fn vector_sizes() -> impl Trait
```



