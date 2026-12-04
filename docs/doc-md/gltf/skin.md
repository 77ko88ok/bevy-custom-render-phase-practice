**gltf > skin**

# Module: skin

## Contents

**Modules**

- [`iter`](#iter) - Iterators.
- [`util`](#util) - Utility functions.

**Structs**

- [`Skin`](#skin) - Joints and matrices defining a skin.

---

## gltf::skin::Skin

*Struct*

Joints and matrices defining a skin.

**Generic Parameters:**
- 'a

**Methods:**

- `fn index(self: &Self) -> usize` - Returns the internal JSON index.
- `fn extensions(self: &Self) -> Option<&Map<String, Value>>` - Returns extension data unknown to this crate version.
- `fn extension_value(self: &Self, ext_name: &str) -> Option<&Value>` - Queries extension data unknown to this crate version.
- `fn extras(self: &Self) -> &'a json::Extras` - Optional application specific data.
- `fn inverse_bind_matrices(self: &Self) -> Option<Accessor<'a>>` - Returns the accessor containing the 4x4 inverse-bind matrices.
- `fn reader<'s, F>(self: &'a Self, get_buffer_data: F) -> Reader<'a, 's, F>` - Constructs a skin reader.
- `fn joints(self: &Self) -> iter::Joints<'a>` - Returns an `Iterator` that visits the skeleton nodes used as joints in
- `fn name(self: &Self) -> Option<&'a str>` - Optional user-defined name for this object.
- `fn skeleton(self: &Self) -> Option<Node<'a>>` - Returns the node used as the skeleton root. When `None`, joints

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## Module: iter

Iterators.



## Module: util

Utility functions.



