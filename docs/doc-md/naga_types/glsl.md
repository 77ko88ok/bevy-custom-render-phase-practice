**naga_types > glsl**

# Module: glsl

## Contents

**Structs**

- [`GlslScalar`](#glslscalar) - Separate type from `naga::Scalar` so that naga can easily add impl's

**Enums**

- [`GlslScalarKind`](#glslscalarkind) - Separate type from `naga::ScalarKind` so that naga can easily add impl's
- [`GlslUniformType`](#glsluniformtype) - A subset of `naga::TypeInner` so that uniforms can be analyzed without pulling in the entire naga IR.
- [`GlslVectorSize`](#glslvectorsize) - Separate type from `naga::VectorSize` so that naga can easily add impl's
- [`Version`](#version) - A GLSL version.

**Constants**

- [`FIRST_INSTANCE_BINDING`](#first_instance_binding)
- [`SUPPORTED_CORE_VERSIONS`](#supported_core_versions) - List of supported `core` GLSL versions.
- [`SUPPORTED_ES_VERSIONS`](#supported_es_versions) - List of supported `es` GLSL versions.

**Type Aliases**

- [`BindingMap`](#bindingmap) - Mapping between resources and bindings.

---

## naga_types::glsl::BindingMap

*Type Alias*: `alloc::collections::BTreeMap<crate::ResourceBinding, u8>`

Mapping between resources and bindings.



## naga_types::glsl::FIRST_INSTANCE_BINDING

*Constant*: `&str`



## naga_types::glsl::GlslScalar

*Struct*

Separate type from `naga::Scalar` so that naga can easily add impl's

**Fields:**
- `kind: GlslScalarKind`
- `width: u8`

**Methods:**


**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## naga_types::glsl::GlslScalarKind

*Enum*

Separate type from `naga::ScalarKind` so that naga can easily add impl's

**Variants:**
- `Sint`
- `Uint`
- `Float`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`



## naga_types::glsl::GlslUniformType

*Enum*

A subset of `naga::TypeInner` so that uniforms can be analyzed without pulling in the entire naga IR.

**Variants:**
- `Scalar(GlslScalar)`
- `Vector{ size: GlslVectorSize, scalar: GlslScalar }`
- `Matrix{ columns: GlslVectorSize, rows: GlslVectorSize, scalar: GlslScalar }`

**Methods:**

- `fn size(self: &Self) -> u32`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## naga_types::glsl::GlslVectorSize

*Enum*

Separate type from `naga::VectorSize` so that naga can easily add impl's

**Variants:**
- `Bi`
- `Tri`
- `Quad`

**Methods:**

- `fn alignment(self: &Self) -> u32`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## naga_types::glsl::SUPPORTED_CORE_VERSIONS

*Constant*: `&[u16]`

List of supported `core` GLSL versions.



## naga_types::glsl::SUPPORTED_ES_VERSIONS

*Constant*: `&[u16]`

List of supported `es` GLSL versions.



## naga_types::glsl::Version

*Enum*

A GLSL version.

**Variants:**
- `Desktop(u16)` - `core` GLSL.
- `Embedded{ version: u16, is_webgl: bool }` - `es` GLSL.

**Methods:**

- `fn new_gles(version: u16) -> Self` - Create a new gles version
- `fn is_es(self: &Self) -> bool` - Returns true if self is `Version::Embedded` (i.e. is a es version)
- `fn is_webgl(self: &Self) -> bool` - Returns true if targeting WebGL
- `fn is_supported(self: &Self) -> bool` - Checks the list of currently supported versions and returns true if it contains the
- `fn supports_io_locations(self: &Self) -> bool`
- `fn supports_explicit_locations(self: &Self) -> bool` - Checks if the version supports all of the explicit layouts:
- `fn supports_early_depth_test(self: &Self) -> bool`
- `fn supports_std140_layout(self: &Self) -> bool`
- `fn supports_std430_layout(self: &Self) -> bool`
- `fn supports_fma_function(self: &Self) -> bool`
- `fn supports_integer_functions(self: &Self) -> bool`
- `fn supports_frexp_function(self: &Self) -> bool`
- `fn supports_derivative_control(self: &Self) -> bool`
- `fn supports_pack_unpack_4x8(self: &Self) -> bool`
- `fn supports_pack_unpack_snorm_2x16(self: &Self) -> bool`
- `fn supports_pack_unpack_unorm_2x16(self: &Self) -> bool`
- `fn supports_pack_unpack_half_2x16(self: &Self) -> bool`

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`



