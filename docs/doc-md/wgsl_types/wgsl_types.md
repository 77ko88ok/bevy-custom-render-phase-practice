**wgsl_types**

# Module: wgsl_types

## Contents

**Modules**

- [`builtin`](#builtin) - Implementation and type-checking of built-in functions, constructors and operators.
- [`conv`](#conv) - Type conversion algorithms.
- [`idents`](#idents) - Static strings of all WGSL predeclared identifiers.
- [`inst`](#inst) - [`Instance`]s of WGSL [`Type`]s.
- [`syntax`](#syntax) - Basic representations of WGSL syntactic elements, such as enums, operators, and
- [`tplt`](#tplt) - Built-in type-generator and function templates.
- [`ty`](#ty) - WGSL [`Type`]s.

**Structs**

- [`CallSignature`](#callsignature) - Function call signature.

**Enums**

- [`ShaderStage`](#shaderstage) - Shader compilation stage.

---

## wgsl_types::CallSignature

*Struct*

Function call signature.

**Fields:**
- `name: String`
- `tplt: Option<Vec<tplt::TpltParam>>`
- `args: Vec<Type>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgsl_types::ShaderStage

*Enum*

Shader compilation stage.

**Variants:**
- `Const` - Shader module creation
- `Override` - Pipeline creation
- `Exec` - Shader execution

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## Module: builtin

Implementation and type-checking of built-in functions, constructors and operators.

### Warning

Some functions are still TODO and are documented as such.

### Functions

See [`call_builtin_fn`]/[`type_builtin_fn`] Individual functions in module [`call`].

### Constructors

See [`call_ctor`]/[`type_ctor`]. Individual functions in module [`ctor`].

### Operators

See [`call_unary_op`]/[`type_unary_op`] and [`call_binary_op`]/[`type_binary_op`].
Individual operators are implemented on the [`Instance`] and [`Type`] types directly
with the `op_*` functions.



## Module: conv

Type conversion algorithms.

Implementation of the [conversion_rank] algorithm and utilities to convert
[`Type`]s and [`Instance`]s using [automatic conversions].

[automatic conversions]: https://www.w3.org/TR/WGSL/#feasible-automatic-conversion



## Module: idents

Static strings of all WGSL predeclared identifiers.



## Module: inst

[`Instance`]s of WGSL [`Type`]s.



## Module: syntax

Basic representations of WGSL syntactic elements, such as enums, operators, and
context-dependent names.



## Module: tplt

Built-in type-generator and function templates.



## Module: ty

WGSL [`Type`]s.



