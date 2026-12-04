**gltf_json > buffer**

# Module: buffer

## Contents

**Structs**

- [`Buffer`](#buffer) - A buffer points to binary data representing geometry, animations, or skins.
- [`Stride`](#stride) - Distance between individual items in a buffer view, measured in bytes.
- [`View`](#view) - A view into a buffer generally representing a subset of the buffer.

**Enums**

- [`Target`](#target) - Specifies the target a GPU buffer should be bound to.

**Constants**

- [`ARRAY_BUFFER`](#array_buffer) - Corresponds to `GL_ARRAY_BUFFER`.
- [`ELEMENT_ARRAY_BUFFER`](#element_array_buffer) - Corresponds to `GL_ELEMENT_ARRAY_BUFFER`.
- [`MAX_BYTE_STRIDE`](#max_byte_stride) - The maximum byte stride.
- [`MIN_BYTE_STRIDE`](#min_byte_stride) - The minimum byte stride.
- [`VALID_TARGETS`](#valid_targets) - All valid GPU buffer targets.

---

## gltf_json::buffer::ARRAY_BUFFER

*Constant*: `u32`

Corresponds to `GL_ARRAY_BUFFER`.



## gltf_json::buffer::Buffer

*Struct*

A buffer points to binary data representing geometry, animations, or skins.

**Fields:**
- `byte_length: crate::validation::USize64` - The length of the buffer in bytes.
- `name: Option<String>` - Optional user-defined name for this object.
- `uri: Option<String>` - The uri of the buffer.  Relative paths are relative to the .gltf file.
- `extensions: Option<extensions::buffer::Buffer>` - Extension specific data.
- `extras: crate::Extras` - Optional application specific data.

**Trait Implementations:**

- **Validate**
  - `fn validate<P, R>(self: &Self, _root: &crate::Root, _path: P, _report: & mut R)`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf_json::buffer::ELEMENT_ARRAY_BUFFER

*Constant*: `u32`

Corresponds to `GL_ELEMENT_ARRAY_BUFFER`.



## gltf_json::buffer::MAX_BYTE_STRIDE

*Constant*: `usize`

The maximum byte stride.



## gltf_json::buffer::MIN_BYTE_STRIDE

*Constant*: `usize`

The minimum byte stride.



## gltf_json::buffer::Stride

*Struct*

Distance between individual items in a buffer view, measured in bytes.

**Tuple Struct**: `(usize)`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Validate**
  - `fn validate<P, R>(self: &Self, _root: &Root, path: P, report: & mut R)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`



## gltf_json::buffer::Target

*Enum*

Specifies the target a GPU buffer should be bound to.

**Variants:**
- `ArrayBuffer` - Corresponds to `GL_ARRAY_BUFFER`.
- `ElementArrayBuffer` - Corresponds to `GL_ELEMENT_ARRAY_BUFFER`.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`



## gltf_json::buffer::VALID_TARGETS

*Constant*: `&[u32]`

All valid GPU buffer targets.



## gltf_json::buffer::View

*Struct*

A view into a buffer generally representing a subset of the buffer.

<https://github.com/KhronosGroup/glTF/tree/master/specification/2.0#reference-bufferview>


**Fields:**
- `buffer: crate::Index<Buffer>` - The parent `Buffer`.
- `byte_length: crate::validation::USize64` - The length of the `BufferView` in bytes.
- `byte_offset: Option<crate::validation::USize64>` - Offset into the parent buffer in bytes.
- `byte_stride: Option<Stride>` - The stride in bytes between vertex attributes or other interleavable data.
- `name: Option<String>` - Optional user-defined name for this object.
- `target: Option<crate::validation::Checked<Target>>` - Optional target the buffer should be bound to.
- `extensions: Option<extensions::buffer::View>` - Extension specific data.
- `extras: crate::Extras` - Optional application specific data.

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Validate**
  - `fn validate<P, R>(self: &Self, _root: &crate::Root, _path: P, _report: & mut R)`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



