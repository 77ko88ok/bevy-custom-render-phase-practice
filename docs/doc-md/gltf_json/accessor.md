**gltf_json > accessor**

# Module: accessor

## Contents

**Modules**

- [`sparse`](#sparse) - Contains data structures for sparse storage.

**Structs**

- [`Accessor`](#accessor) - A typed view into a buffer view.
- [`GenericComponentType`](#genericcomponenttype) - The data type of a generic vertex attribute.
- [`IndexComponentType`](#indexcomponenttype) - The data type of an index.

**Enums**

- [`ComponentType`](#componenttype) - The component data type.
- [`Type`](#type) - Specifies whether an attribute, vector, or matrix.

**Constants**

- [`BYTE`](#byte) - Corresponds to `GL_BYTE`.
- [`FLOAT`](#float) - Corresponds to `GL_FLOAT`.
- [`SHORT`](#short) - Corresponds to `GL_SHORT`.
- [`UNSIGNED_BYTE`](#unsigned_byte) - Corresponds to `GL_UNSIGNED_BYTE`.
- [`UNSIGNED_INT`](#unsigned_int) - Corresponds to `GL_UNSIGNED_INT`.
- [`UNSIGNED_SHORT`](#unsigned_short) - Corresponds to `GL_UNSIGNED_SHORT`.
- [`VALID_ACCESSOR_TYPES`](#valid_accessor_types) - All valid accessor types.
- [`VALID_COMPONENT_TYPES`](#valid_component_types) - All valid generic vertex attribute component types.
- [`VALID_INDEX_TYPES`](#valid_index_types) - All valid index component types.

---

## gltf_json::accessor::Accessor

*Struct*

A typed view into a buffer view.

**Fields:**
- `buffer_view: Option<crate::Index<buffer::View>>` - The parent buffer view this accessor reads from.
- `byte_offset: Option<crate::validation::USize64>` - The offset relative to the start of the parent `BufferView` in bytes.
- `count: crate::validation::USize64` - The number of components within the buffer view - not to be confused
- `component_type: crate::validation::Checked<GenericComponentType>` - The data type of components in the attribute.
- `extensions: Option<extensions::accessor::Accessor>` - Extension specific data.
- `extras: crate::Extras` - Optional application specific data.
- `type_: crate::validation::Checked<Type>` - Specifies if the attribute is a scalar, vector, or matrix.
- `min: Option<serde_json::Value>` - Minimum value of each component in this attribute.
- `max: Option<serde_json::Value>` - Maximum value of each component in this attribute.
- `name: Option<String>` - Optional user-defined name for this object.
- `normalized: bool` - Specifies whether integer data values should be normalized.
- `sparse: Option<sparse::Sparse>` - Sparse storage of attributes that deviate from their initialization

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Validate**
  - `fn validate<P, R>(self: &Self, _root: &crate::Root, _path: P, _report: & mut R)`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## gltf_json::accessor::BYTE

*Constant*: `u32`

Corresponds to `GL_BYTE`.



## gltf_json::accessor::ComponentType

*Enum*

The component data type.

**Variants:**
- `I8` - Corresponds to `GL_BYTE`.
- `U8` - Corresponds to `GL_UNSIGNED_BYTE`.
- `I16` - Corresponds to `GL_SHORT`.
- `U16` - Corresponds to `GL_UNSIGNED_SHORT`.
- `U32` - Corresponds to `GL_UNSIGNED_INT`.
- `F32` - Corresponds to `GL_FLOAT`.

**Methods:**

- `fn size(self: &Self) -> usize` - Returns the number of bytes this value represents.
- `fn as_gl_enum(self: Self) -> u32` - Returns the corresponding `GLenum`.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## gltf_json::accessor::FLOAT

*Constant*: `u32`

Corresponds to `GL_FLOAT`.



## gltf_json::accessor::GenericComponentType

*Struct*

The data type of a generic vertex attribute.

**Tuple Struct**: `(ComponentType)`

**Traits:** Copy

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf_json::accessor::IndexComponentType

*Struct*

The data type of an index.

**Tuple Struct**: `(ComponentType)`

**Traits:** Copy

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf_json::accessor::SHORT

*Constant*: `u32`

Corresponds to `GL_SHORT`.



## gltf_json::accessor::Type

*Enum*

Specifies whether an attribute, vector, or matrix.

**Variants:**
- `Scalar` - Scalar quantity.
- `Vec2` - 2D vector.
- `Vec3` - 3D vector.
- `Vec4` - 4D vector.
- `Mat2` - 2x2 matrix.
- `Mat3` - 3x3 matrix.
- `Mat4` - 4x4 matrix.

**Methods:**

- `fn multiplicity(self: &Self) -> usize` - Returns the equivalent number of scalar quantities this type represents.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`



## gltf_json::accessor::UNSIGNED_BYTE

*Constant*: `u32`

Corresponds to `GL_UNSIGNED_BYTE`.



## gltf_json::accessor::UNSIGNED_INT

*Constant*: `u32`

Corresponds to `GL_UNSIGNED_INT`.



## gltf_json::accessor::UNSIGNED_SHORT

*Constant*: `u32`

Corresponds to `GL_UNSIGNED_SHORT`.



## gltf_json::accessor::VALID_ACCESSOR_TYPES

*Constant*: `&[&str]`

All valid accessor types.



## gltf_json::accessor::VALID_COMPONENT_TYPES

*Constant*: `&[u32]`

All valid generic vertex attribute component types.



## gltf_json::accessor::VALID_INDEX_TYPES

*Constant*: `&[u32]`

All valid index component types.



## Module: sparse

Contains data structures for sparse storage.



