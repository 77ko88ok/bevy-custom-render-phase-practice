**gltf_json > image**

# Module: image

## Contents

**Structs**

- [`Image`](#image) - Image data used to create a texture.
- [`MimeType`](#mimetype) - An image MIME type.

**Constants**

- [`VALID_MIME_TYPES`](#valid_mime_types) - All valid MIME types.

---

## gltf_json::image::Image

*Struct*

Image data used to create a texture.

**Fields:**
- `buffer_view: Option<crate::Index<buffer::View>>` - The index of the buffer view that contains the image. Use this instead of
- `mime_type: Option<MimeType>` - The image's MIME type.
- `name: Option<String>` - Optional user-defined name for this object.
- `uri: Option<String>` - The uri of the image.  Relative paths are relative to the .gltf file.
- `extensions: Option<extensions::image::Image>` - Extension specific data.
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



## gltf_json::image::MimeType

*Struct*

An image MIME type.

**Tuple Struct**: `(String)`

**Traits:** Validate

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## gltf_json::image::VALID_MIME_TYPES

*Constant*: `&[&str]`

All valid MIME types.



