**gltf > image**

# Module: image

## Contents

**Structs**

- [`Image`](#image) - Image data used to create a texture.

**Enums**

- [`Source`](#source) - Describes an image data source.

---

## gltf::image::Image

*Struct*

Image data used to create a texture.

**Generic Parameters:**
- 'a

**Methods:**

- `fn index(self: &Self) -> usize` - Returns the internal JSON index.
- `fn name(self: &Self) -> Option<&'a str>` - Optional user-defined name for this object.
- `fn source(self: &Self) -> Source<'a>` - Returns the image data source.
- `fn extensions(self: &Self) -> Option<&Map<String, Value>>` - Returns extension data unknown to this crate version.
- `fn extension_value(self: &Self, ext_name: &str) -> Option<&Value>` - Queries extension data unknown to this crate version.
- `fn extras(self: &Self) -> &'a json::Extras` - Optional application specific data.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::image::Source

*Enum*

Describes an image data source.

**Generic Parameters:**
- 'a

**Variants:**
- `View{ view: buffer::View<'a>, mime_type: &'a str }` - Image data is contained in a buffer view.
- `Uri{ uri: &'a str, mime_type: Option<&'a str> }` - Image data is contained in an external data source.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



