**wgsl_types > builtin**

# Module: builtin

## Contents

**Modules**

- [`call`](#call) - Built-in functions call implementations.
- [`ctor`](#ctor) - Constructor implementations, including zero-value constructors.

**Functions**

- [`builtin_type`](#builtin_type) - Constructs a builtin type.
- [`call_binary_op`](#call_binary_op) - Call a binary operator.
- [`call_builtin_fn`](#call_builtin_fn) - Call a built-in function.
- [`call_ctor`](#call_ctor) - Call a constructor.
- [`call_unary_op`](#call_unary_op) - Call a unary operator.

---

## wgsl_types::builtin::builtin_type

*Function*

Constructs a builtin type.

Includes all builtin types such as `vec3<f32>`,
but does not include their predeclared aliases (`vec3f`).

```rust
fn builtin_type(name: &str, tplt: Option<&[crate::TpltParam]>) -> Result<crate::Type, crate::Error>
```



## Module: call

Built-in functions call implementations.

Functions bear the same name as the WGSL counterpart.
Functions that take template parameters are suffixed with `_t` and take `tplt_*` arguments.

### Warning

Some functions are still TODO and are documented as such.
Derivatives and texture functions are also missing.

### Usage quirks

* The arguments must be [loaded][Type::loaded].
* User-defined functions can shadow WGSL built-in functions.
* Type aliases must be resolved: WGSL allows calling functions with the name of the alias.



## wgsl_types::builtin::call_binary_op

*Function*

Call a binary operator.

The arguments must be [loaded][Type::loaded].

In practice, `&&` and `||` operators are short-circuiting. Calling these operators here
does not perform short-circuiting, as `lhs` and `rhs` are already computed.

```rust
fn call_binary_op(op: crate::BinaryOperator, lhs: &crate::Instance, rhs: &crate::Instance, stage: crate::ShaderStage) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call_builtin_fn

*Function*

Call a built-in function.

The arguments must be [loaded][Type::loaded].

Includes built-in constructors and zero-value constructors, *except* the struct
zero-value constructor, since it requires knowledge of the struct type.
See [`call_ctor`] or [`Instance::zero_value`] for that.

Some functions are still TODO, see [`call`] for the list of functions and statuses.

```rust
fn call_builtin_fn(name: &str, tplt: Option<&[crate::TpltParam]>, args: &[crate::Instance], stage: crate::ShaderStage) -> Result<Option<crate::Instance>, crate::Error>
```



## wgsl_types::builtin::call_ctor

*Function*

Call a constructor.

The arguments must be [loaded][Type::loaded].

```rust
fn call_ctor(ty: &crate::Type, args: &[crate::Instance], stage: crate::ShaderStage) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call_unary_op

*Function*

Call a unary operator.

The arguments must be [loaded][Type::loaded].

```rust
fn call_unary_op(operator: crate::UnaryOperator, operand: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## Module: ctor

Constructor implementations, including zero-value constructors.

Functions bear the same name as the WGSL counterpart.
Functions that take template parameters are suffixed with `_t` and take `tplt_*` arguments.

### Usage quirks

* The arguments must be [loaded][Type::loaded].
* The struct constructor is a bit special since it is the only user-defined type.
  Use [`struct_ctor`] and [`typecheck_struct_ctor`] for structs.
* User-defined functions can shadow WGSL built-in functions.
* Type aliases must be resolved: WGSL allows calling functions with the name of the alias.



