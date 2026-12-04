**gltf > buffer**

# Module: buffer

## Contents

**Structs**

- [`Buffer`](#buffer) - A buffer points to binary data representing geometry, animations, or skins.
- [`View`](#view) - A view into a buffer generally representing a subset of the buffer.

**Enums**

- [`Source`](#source) - Describes a buffer data source.

---

## gltf::buffer::Buffer

*Struct*

A buffer points to binary data representing geometry, animations, or skins.

**Generic Parameters:**
- 'a

**Methods:**

- `fn index(self: &Self) -> usize` - Returns the internal JSON index.
- `fn source(self: &Self) -> Source<'a>` - Returns the buffer data source.
- `fn length(self: &Self) -> usize` - The length of the buffer in bytes.
- `fn name(self: &Self) -> Option<&'a str>` - Optional user-defined name for this object.
- `fn extensions(self: &Self) -> Option<&Map<String, Value>>` - Returns extension data unknown to this crate version.
- `fn extension_value(self: &Self, ext_name: &str) -> Option<&Value>` - Queries extension data unknown to this crate version.
- `fn extras(self: &Self) -> &'a json::Extras` - Optional application specific data.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## gltf::buffer::Source

*Enum*

Describes a buffer data source.

**Generic Parameters:**
- 'a

**Variants:**
- `Bin` - Buffer data is contained in the `BIN` section of binary glTF.
- `Uri(&'a str)` - Buffer data is contained in an external data source.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::buffer::View

*Struct*

A view into a buffer generally representing a subset of the buffer.

**Generic Parameters:**
- 'a

**Methods:**

- `fn index(self: &Self) -> usize` - Returns the internal JSON index.
- `fn buffer(self: &Self) -> Buffer<'a>` - Returns the parent `Buffer`.
- `fn length(self: &Self) -> usize` - Returns the length of the buffer view in bytes.
- `fn offset(self: &Self) -> usize` - Returns the offset into the parent buffer in bytes.
- `fn stride(self: &Self) -> Option<usize>` - Returns the stride in bytes between vertex attributes or other interleavable
- `fn name(self: &Self) -> Option<&'a str>` - Optional user-defined name for this object.
- `fn target(self: &Self) -> Option<Target>` - Optional target the buffer should be bound to.
- `fn extensions(self: &Self) -> Option<&Map<String, Value>>` - Returns extension data unknown to this crate version.
- `fn extension_value(self: &Self, ext_name: &str) -> Option<&Value>` - Queries extension data unknown to this crate version.
- `fn extras(self: &Self) -> &'a json::Extras` - Optional application specific data.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



