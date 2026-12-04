**bevy_gltf > vertex_attributes**

# Module: vertex_attributes

## Contents

**Enums**

- [`AccessFailed`](#accessfailed) - An error that occurs when accessing buffer data
- [`ConvertAttributeError`](#convertattributeerror) - Errors that can occur during the `convert_attribute` function.

**Functions**

- [`convert_attribute`](#convert_attribute) - map glTF vertex attributes into their `MeshVertexAttribute` forms, optionally

---

## bevy_gltf::vertex_attributes::AccessFailed

*Enum*

An error that occurs when accessing buffer data

**Variants:**
- `MalformedData` - Accessing the data failed because of an issue like a mismatch in stride,
- `UnsupportedFormat` - The format supplied is unsupported for this operation.

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_gltf::vertex_attributes::ConvertAttributeError

*Enum*

Errors that can occur during the `convert_attribute` function.

**Variants:**
- `WrongFormat(String, bevy_mesh::VertexFormat, String, bevy_mesh::VertexFormat)` - The loaded format ws different than the attribute's intended format.
- `AccessFailed(AccessFailed, usize)` - Fetching values from the glTF Accessor failed
- `UnknownName(String)` - A vertex attribute name was not one of the gltf crate's well-known attributes,

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## bevy_gltf::vertex_attributes::convert_attribute

*Function*

map glTF vertex attributes into their `MeshVertexAttribute` forms, optionally
converting values if necessary.

```rust
fn convert_attribute(semantic: gltf::Semantic, accessor: gltf::Accessor, buffer_data: &Vec<Vec<u8>>, custom_vertex_attributes: &bevy_platform::collections::HashMap<Box<str>, bevy_mesh::MeshVertexAttribute>, convert_coordinates: bool) -> Result<(bevy_mesh::MeshVertexAttribute, bevy_mesh::VertexAttributeValues), ConvertAttributeError>
```



