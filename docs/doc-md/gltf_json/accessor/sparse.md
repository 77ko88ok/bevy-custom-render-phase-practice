**gltf_json > accessor > sparse**

# Module: accessor::sparse

## Contents

**Structs**

- [`Indices`](#indices) - Indices of those attributes that deviate from their initialization value.
- [`Sparse`](#sparse) - Sparse storage of attributes that deviate from their initialization value.
- [`Values`](#values) - Array of size `count * number_of_components` storing the displaced

---

## gltf_json::accessor::sparse::Indices

*Struct*

Indices of those attributes that deviate from their initialization value.

**Fields:**
- `buffer_view: crate::Index<buffer::View>` - The parent buffer view containing the sparse indices.
- `byte_offset: crate::validation::USize64` - The offset relative to the start of the parent `BufferView` in bytes.
- `component_type: crate::validation::Checked<IndexComponentType>` - The data type of each index.
- `extensions: Option<extensions::accessor::sparse::Indices>` - Extension specific data.
- `extras: crate::Extras` - Optional application specific data.

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Validate**
  - `fn validate<P, R>(self: &Self, _root: &crate::Root, _path: P, _report: & mut R)`



## gltf_json::accessor::sparse::Sparse

*Struct*

Sparse storage of attributes that deviate from their initialization value.

**Fields:**
- `count: crate::validation::USize64` - The number of attributes encoded in this sparse accessor.
- `indices: Indices` - Index array of size `count` that points to those accessor attributes
- `values: Values` - Array of size `count * number_of_components` storing the displaced
- `extensions: Option<extensions::accessor::sparse::Sparse>` - Extension specific data.
- `extras: crate::Extras` - Optional application specific data.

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



## gltf_json::accessor::sparse::Values

*Struct*

Array of size `count * number_of_components` storing the displaced
accessor attributes pointed by `accessor::sparse::Indices`.

**Fields:**
- `buffer_view: crate::Index<buffer::View>` - The parent buffer view containing the sparse indices.
- `byte_offset: crate::validation::USize64` - The offset relative to the start of the parent buffer view in bytes.
- `extensions: Option<extensions::accessor::sparse::Values>` - Extension specific data.
- `extras: crate::Extras` - Optional application specific data.

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Validate**
  - `fn validate<P, R>(self: &Self, _root: &crate::Root, _path: P, _report: & mut R)`



