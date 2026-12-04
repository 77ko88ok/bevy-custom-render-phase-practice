**bevy_mesh > mesh > MeshDeserializer**

# Module: mesh::MeshDeserializer

## Contents

**Functions**

- [`add_custom_vertex_attribute`](#add_custom_vertex_attribute) - Register a custom vertex attribute to the deserializer. Custom vertex attributes that were not added with this method will be ignored while deserializing.

---

## bevy_mesh::mesh::MeshDeserializer::add_custom_vertex_attribute

*Function*

Register a custom vertex attribute to the deserializer. Custom vertex attributes that were not added with this method will be ignored while deserializing.

```rust
fn add_custom_vertex_attribute(self: & mut Self, name: &str, attribute: MeshVertexAttribute) -> & mut Self
```



