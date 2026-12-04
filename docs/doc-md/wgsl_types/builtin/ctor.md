**wgsl_types > builtin > ctor**

# Module: builtin::ctor

## Contents

**Functions**

- [`array`](#array) - `array()` constructor.
- [`array_t`](#array_t) - `array<T,N>()` constructor.
- [`bool`](#bool) - `bool()` constructor.
- [`f16`](#f16) - `f16()` constructor.
- [`f32`](#f32) - `f32()` constructor.
- [`f64`](#f64) - `f64()` constructor (naga extension).
- [`i32`](#i32) - `i32()` constructor.
- [`i64`](#i64) - `i64()` constructor (naga extension).
- [`is_ctor`](#is_ctor) - Check if a function name could correspond to a built-in constructor function.
- [`mat`](#mat) - `matCxR()` constructor.
- [`mat_t`](#mat_t) - `matCxR<T>()` constructor.
- [`struct_ctor`](#struct_ctor) - User-defined struct constructor.
- [`type_ctor`](#type_ctor) - Compute the return type of calling a built-in constructor function.
- [`typecheck_struct_ctor`](#typecheck_struct_ctor) - Check a struct constructor call signature.
- [`u32`](#u32) - `u32()` constructor.
- [`u64`](#u64) - `u64()` constructor (naga extension).
- [`vec`](#vec) - `vecN()` constructor.
- [`vec_t`](#vec_t) - `vecN<T>()` constructor.

---

## wgsl_types::builtin::ctor::array

*Function*

`array()` constructor.

Reference: <https://www.w3.org/TR/WGSL/#array-builtin>

```rust
fn array(args: &[crate::Instance]) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::ctor::array_t

*Function*

`array<T,N>()` constructor.

Reference: <https://www.w3.org/TR/WGSL/#array-builtin>

```rust
fn array_t(tplt_ty: &crate::Type, tplt_n: usize, args: &[crate::Instance]) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::ctor::bool

*Function*

`bool()` constructor.

Reference: <https://www.w3.org/TR/WGSL/#bool-builtin>

```rust
fn bool(a1: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::ctor::f16

*Function*

`f16()` constructor.

Reference: <https://www.w3.org/TR/WGSL/#f16-builtin>

```rust
fn f16(a1: &crate::Instance, stage: crate::ShaderStage) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::ctor::f32

*Function*

`f32()` constructor.

Reference: <https://www.w3.org/TR/WGSL/#f32-builtin>

```rust
fn f32(a1: &crate::Instance, stage: crate::ShaderStage) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::ctor::f64

*Function*

`f64()` constructor (naga extension).

TODO: This built-in is not implemented!

```rust
fn f64(_a1: &crate::Instance, _stage: crate::ShaderStage) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::ctor::i32

*Function*

`i32()` constructor.

Reference: <https://www.w3.org/TR/WGSL/#i32-builtin>

```rust
fn i32(a1: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::ctor::i64

*Function*

`i64()` constructor (naga extension).

TODO: This built-in is not implemented!

```rust
fn i64(_a1: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::ctor::is_ctor

*Function*

Check if a function name could correspond to a built-in constructor function.

Warning: WGSL allows shadowing built-in functions. Check that a user-defined
function does not shadow the built-in one.

```rust
fn is_ctor(name: &str) -> bool
```



## wgsl_types::builtin::ctor::mat

*Function*

`matCxR()` constructor.

Reference: <https://www.w3.org/TR/WGSL/#mat2x2-builtin>

```rust
fn mat(c: usize, r: usize, args: &[crate::Instance]) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::ctor::mat_t

*Function*

`matCxR<T>()` constructor.

Expects `tplt_ty` to be valid (a float).

Reference: <https://www.w3.org/TR/WGSL/#mat2x2-builtin>

```rust
fn mat_t(c: usize, r: usize, tplt_ty: &crate::Type, args: &[crate::Instance], stage: crate::ShaderStage) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::ctor::struct_ctor

*Function*

User-defined struct constructor.

```rust
fn struct_ctor(struct_ty: &crate::StructType, args: &[crate::Instance]) -> Result<crate::StructInstance, crate::Error>
```



## wgsl_types::builtin::ctor::type_ctor

*Function*

Compute the return type of calling a built-in constructor function.

The arguments must be [loaded][Type::loaded].

Includes built-in constructors and zero-value constructors, *but not* the struct
constructors, since they require knowledge of the struct type.
You can type-check a struct constructor call with [`typecheck_struct_ctor`].

```rust
fn type_ctor(name: &str, tplt: Option<&[crate::TpltParam]>, args: &[crate::Type]) -> Result<crate::Type, crate::Error>
```



## wgsl_types::builtin::ctor::typecheck_struct_ctor

*Function*

Check a struct constructor call signature.

Validates the type and number of arguments passed.

```rust
fn typecheck_struct_ctor(struct_ty: &crate::StructType, args: &[crate::Type]) -> Result<(), crate::Error>
```



## wgsl_types::builtin::ctor::u32

*Function*

`u32()` constructor.

Reference: <https://www.w3.org/TR/WGSL/#u32-builtin>

```rust
fn u32(a1: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::ctor::u64

*Function*

`u64()` constructor (naga extension).

TODO: This built-in is not implemented!

```rust
fn u64(_a1: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::ctor::vec

*Function*

`vecN()` constructor.

Reference: <https://www.w3.org/TR/WGSL/#vec2-builtin>

```rust
fn vec(n: usize, args: &[crate::Instance]) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::ctor::vec_t

*Function*

`vecN<T>()` constructor.

Expects `tplt_ty` to be valid (a scalar).

Reference: <https://www.w3.org/TR/WGSL/#vec2-builtin>

```rust
fn vec_t(n: usize, tplt_ty: &crate::Type, args: &[crate::Instance], stage: crate::ShaderStage) -> Result<crate::Instance, crate::Error>
```



