**bevy_pbr > prepass > prepass_bindings**

# Module: prepass::prepass_bindings

## Contents

**Functions**

- [`get_bind_group_layout_entries`](#get_bind_group_layout_entries)
- [`get_bindings`](#get_bindings)

---

## bevy_pbr::prepass::prepass_bindings::get_bind_group_layout_entries

*Function*

```rust
fn get_bind_group_layout_entries(layout_key: crate::MeshPipelineViewLayoutKey) -> [Option<bevy_render::render_resource::BindGroupLayoutEntryBuilder>; 4]
```



## bevy_pbr::prepass::prepass_bindings::get_bindings

*Function*

```rust
fn get_bindings(prepass_textures: Option<&bevy_core_pipeline::prepass::ViewPrepassTextures>) -> [Option<bevy_render::render_resource::TextureView>; 4]
```



