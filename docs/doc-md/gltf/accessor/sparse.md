**gltf > accessor > sparse**

# Module: accessor::sparse

## Contents

**Structs**

- [`Indices`](#indices) - Indices of those attributes that deviate from their initialization value.
- [`Sparse`](#sparse) - Sparse storage of attributes that deviate from their initialization value.
- [`Values`](#values) - Array of size `count * number_of_components` storing the displaced accessor

**Enums**

- [`IndexType`](#indextype) - The index data type.

---

## gltf::accessor::sparse::IndexType

*Enum*

The index data type.

**Variants:**
- `U8` - Corresponds to `GL_UNSIGNED_BYTE`.
- `U16` - Corresponds to `GL_UNSIGNED_SHORT`.
- `U32` - Corresponds to `GL_UNSIGNED_INT`.

**Methods:**

- `fn size(self: &Self) -> usize` - Returns the number of bytes this value represents.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::accessor::sparse::Indices

*Struct*

Indices of those attributes that deviate from their initialization value.

**Generic Parameters:**
- 'a

**Methods:**

- `fn view(self: &Self) -> buffer::View<'a>` - Returns the buffer view containing the sparse indices.
- `fn offset(self: &Self) -> usize` - The offset relative to the start of the parent buffer view in bytes.
- `fn index_type(self: &Self) -> IndexType` - The data type of each index.
- `fn extras(self: &Self) -> &'a json::Extras` - Optional application specific data.



## gltf::accessor::sparse::Sparse

*Struct*

Sparse storage of attributes that deviate from their initialization value.

**Generic Parameters:**
- 'a

**Methods:**

- `fn count(self: &Self) -> usize` - Returns the number of attributes encoded in this sparse accessor.
- `fn indices(self: &Self) -> Indices<'a>` - Returns an index array of size `count` that points to those accessor
- `fn values(self: &Self) -> Values<'a>` - Returns an array of size `count * number_of_components`, storing the
- `fn extras(self: &Self) -> &'a json::Extras` - Optional application specific data.



## gltf::accessor::sparse::Values

*Struct*

Array of size `count * number_of_components` storing the displaced accessor
attributes pointed by `accessor::sparse::Indices`.

**Generic Parameters:**
- 'a

**Methods:**

- `fn view(self: &Self) -> buffer::View<'a>` - Returns the buffer view containing the sparse values.
- `fn offset(self: &Self) -> usize` - The offset relative to the start of the parent buffer view in bytes.
- `fn extras(self: &Self) -> &'a json::Extras` - Optional application specific data.



