**bevy_mesh > mikktspace**

# Module: mikktspace

## Contents

**Enums**

- [`GenerateTangentsError`](#generatetangentserror) - Failed to generate tangents for the mesh.

---

## bevy_mesh::mikktspace::GenerateTangentsError

*Enum*

Failed to generate tangents for the mesh.

**Variants:**
- `UnsupportedTopology(wgpu_types::PrimitiveTopology)`
- `MissingIndices`
- `MissingVertexAttribute(&'static str)`
- `InvalidVertexAttributeFormat(&'static str, wgpu_types::VertexFormat)`
- `MikktspaceError(bevy_mikktspace::GenerateTangentSpaceError)`
- `MeshAccessError(crate::MeshAccessError)`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: bevy_mikktspace::GenerateTangentSpaceError) -> Self`
- **From**
  - `fn from(source: MeshAccessError) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`



