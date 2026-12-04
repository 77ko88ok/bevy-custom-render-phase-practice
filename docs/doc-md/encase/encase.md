**encase**

# Module: encase

## Contents

**Modules**

- [`internal`](#internal)
- [`matrix`](#matrix) - Module containing items necessary to implement `ShaderType` for matrices
- [`rts_array`](#rts_array) - Module containing items necessary to implement `ShaderType` for runtime-sized arrays
- [`vector`](#vector) - Module containing items necessary to implement `ShaderType` for vectors

**Macros**

- [`impl_matrix`](#impl_matrix) - Used to implement `ShaderType` for the given matrix type
- [`impl_rts_array`](#impl_rts_array) - Used to implement `ShaderType` for the given runtime-sized array type
- [`impl_vector`](#impl_vector) - Used to implement `ShaderType` for the given vector type
- [`impl_wrapper`](#impl_wrapper) - Used to implement `ShaderType` for the given wrapper type

---

## encase::impl_matrix

*Declarative Macro*

Used to implement `ShaderType` for the given matrix type

The given matrix type should implement any combination of
[`AsRefMatrixParts`], [`AsMutMatrixParts`], [`FromMatrixParts`]
depending on needed capability (they can also be derived via `$using`)

# Args

- `$c` nr of columns the given matrix contains

- `$r` nr of rows the given matrix contains

- `$type` the type (representing a matrix) for which `ShaderType` will be implemented for

- `$generics` \[optional\] generics that will be passed into the `impl< >`

- `$el_type` \[optional\] inner element type of the matrix (should implement [`MatrixScalar`])

- `$using` \[optional\] can be any combination of `AsRef AsMut From`

```rust
macro_rules! impl_matrix {
    ($c:literal, $r:literal, $type:ty $( ; using $($using:tt)* )?) => { ... };
    ($c:literal, $r:literal, $type:ty; ($($generics:tt)*) $( ; using $($using:tt)* )?) => { ... };
    ($c:literal, $r:literal, $type:ty, $el_ty:ty $( ; using $($using:tt)* )?) => { ... };
}
```



## encase::impl_rts_array

*Declarative Macro*

Used to implement `ShaderType` for the given runtime-sized array type

The given runtime-sized array type should implement [`Length`] and optionally [`Truncate`]
depending on needed capability (they can also be derived via `$using`)

# Args

- `$type` the type (representing a runtime-sized array) for which `ShaderType` will be implemented for

- `$generics` \[optional\] generics that will be passed into the `impl< >`

- `$using` \[optional\] can be any combination of `len truncate`

```rust
macro_rules! impl_rts_array {
    ($type:ty $( ; using $($using:tt)* )?) => { ... };
    ($type:ty; ($($generics:tt)*) $( ; using $($using:tt)* )?) => { ... };
}
```



## encase::impl_vector

*Declarative Macro*

Used to implement `ShaderType` for the given vector type

The given vector type should implement any combination of
[`AsRefVectorParts`], [`AsMutVectorParts`], [`FromVectorParts`]
depending on needed capability (they can also be derived via `$using`)

# Args

- `$n` nr of elements the given vector contains

- `$type` the type (representing a vector) for which `ShaderType` will be implemented for

- `$generics` \[optional\] generics that will be passed into the `impl< >`

- `$el_type` \[optional\] inner element type of the vector (should implement [`VectorScalar`])

- `$using` \[optional\] can be any combination of `AsRef AsMut From`

```rust
macro_rules! impl_vector {
    ($n:literal, $type:ty $( ; using $($using:tt)* )?) => { ... };
    ($n:literal, $type:ty; ($($generics:tt)*) $( ; using $($using:tt)* )?) => { ... };
    ($n:literal, $type:ty, $el_ty:ty $( ; using $($using:tt)* )?) => { ... };
}
```



## encase::impl_wrapper

*Declarative Macro*

Used to implement `ShaderType` for the given wrapper type

# Args

- `$type` the type (representing a wrapper) for which `ShaderType` will be implemented for

- `$generics` \[optional\] generics that will be passed into the `impl< >`

- `$using` \[optional\] can be any combination of `Ref{ X } Mut{ X } From{ X }`
  (where `X` denotes a possible function call)

```rust
macro_rules! impl_wrapper {
    ($type:ty; using $($using:tt)*) => { ... };
    ($type:ty; ($($generics:tt)*); using $($using:tt)*) => { ... };
}
```



## Module: internal



## Module: matrix

Module containing items necessary to implement `ShaderType` for matrices



## Module: rts_array

Module containing items necessary to implement `ShaderType` for runtime-sized arrays



## Module: vector

Module containing items necessary to implement `ShaderType` for vectors



