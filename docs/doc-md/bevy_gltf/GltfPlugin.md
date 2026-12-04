**bevy_gltf > GltfPlugin**

# Module: GltfPlugin

## Contents

**Functions**

- [`add_custom_vertex_attribute`](#add_custom_vertex_attribute) - Register a custom vertex attribute so that it is recognized when loading a glTF file with the [`GltfLoader`].

---

## bevy_gltf::GltfPlugin::add_custom_vertex_attribute

*Function*

Register a custom vertex attribute so that it is recognized when loading a glTF file with the [`GltfLoader`].

`name` must be the attribute name as found in the glTF data, which must start with an underscore.
See [this section of the glTF specification](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html#meshes-overview)
for additional details on custom attributes.

```rust
fn add_custom_vertex_attribute(self: Self, name: &str, attribute: MeshVertexAttribute) -> Self
```



