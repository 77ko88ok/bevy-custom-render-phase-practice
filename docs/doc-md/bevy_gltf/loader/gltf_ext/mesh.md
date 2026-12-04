**bevy_gltf > loader > gltf_ext > mesh**

# Module: loader::gltf_ext::mesh

## Contents

**Functions**

- [`primitive_topology`](#primitive_topology) - Maps the `primitive_topology` from glTF to `wgpu`.

---

## bevy_gltf::loader::gltf_ext::mesh::primitive_topology

*Function*

Maps the `primitive_topology` from glTF to `wgpu`.

```rust
fn primitive_topology(mode: gltf::Mode) -> Result<bevy_mesh::PrimitiveTopology, crate::GltfError>
```



