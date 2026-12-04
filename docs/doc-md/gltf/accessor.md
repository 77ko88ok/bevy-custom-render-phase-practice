**gltf > accessor**

# Module: accessor

## Contents

**Modules**

- [`sparse`](#sparse) - Contains data structures for sparse storage.
- [`util`](#util) - Utility functions.

**Structs**

- [`Accessor`](#accessor) - A typed view into a buffer view.

---

## gltf::accessor::Accessor

*Struct*

A typed view into a buffer view.

**Generic Parameters:**
- 'a

**Methods:**

- `fn index(self: &Self) -> usize` - Returns the internal JSON index.
- `fn size(self: &Self) -> usize` - Returns the size of each component that this accessor describes.
- `fn view(self: &Self) -> Option<buffer::View<'a>>` - Returns the buffer view this accessor reads from.
- `fn offset(self: &Self) -> usize` - Returns the offset relative to the start of the parent buffer view in bytes.
- `fn count(self: &Self) -> usize` - Returns the number of components within the buffer view - not to be confused
- `fn data_type(self: &Self) -> DataType` - Returns the data type of components in the attribute.
- `fn extensions(self: &Self) -> Option<&Map<String, Value>>` - Returns extension data unknown to this crate version.
- `fn extension_value(self: &Self, ext_name: &str) -> Option<&Value>` - Queries extension data unknown to this crate version.
- `fn extras(self: &Self) -> &'a json::Extras` - Optional application specific data.
- `fn dimensions(self: &Self) -> Dimensions` - Specifies if the attribute is a scalar, vector, or matrix.
- `fn min(self: &Self) -> Option<json::Value>` - Returns the minimum value of each component in this attribute.
- `fn max(self: &Self) -> Option<json::Value>` - Returns the maximum value of each component in this attribute.
- `fn name(self: &Self) -> Option<&'a str>` - Optional user-defined name for this object.
- `fn normalized(self: &Self) -> bool` - Specifies whether integer data values should be normalized.
- `fn sparse(self: &Self) -> Option<sparse::Sparse<'a>>` - Returns sparse storage of attributes that deviate from their initialization

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## Module: sparse

Contains data structures for sparse storage.



## Module: util

Utility functions.



