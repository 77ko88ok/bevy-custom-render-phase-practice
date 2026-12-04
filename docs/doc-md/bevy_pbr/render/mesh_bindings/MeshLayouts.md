**bevy_pbr > render > mesh_bindings > MeshLayouts**

# Module: render::mesh_bindings::MeshLayouts

## Contents

**Functions**

- [`morphed`](#morphed) - Creates the bind group for meshes with no skins but morph targets.
- [`morphed_motion`](#morphed_motion) - Creates the bind group for meshes with no skins but morph targets, in
- [`morphed_skinned`](#morphed_skinned) - Creates the bind group for meshes with skins and morph targets.
- [`skinned`](#skinned) - Creates the bind group for skinned meshes with no morph targets.
- [`skinned_motion`](#skinned_motion) - Creates the bind group for skinned meshes with no morph targets, with

---

## bevy_pbr::render::mesh_bindings::MeshLayouts::morphed

*Function*

Creates the bind group for meshes with no skins but morph targets.

```rust
fn morphed(self: &Self, render_device: &RenderDevice, pipeline_cache: &PipelineCache, model: &BindingResource, metadata: &Buffer, current_weights: &Buffer, targets: MorphTargetsResource, maybe_morph_descriptors: Option<&Buffer>) -> BindGroup
```



## bevy_pbr::render::mesh_bindings::MeshLayouts::morphed_motion

*Function*

Creates the bind group for meshes with no skins but morph targets, in
addition to the infrastructure to compute motion vectors.

`current_weights` is the buffer of morph weights for this frame;
`prev_weights` is the buffer for the previous frame. The latter is used
for motion vector computation. If there is no such applicable buffer,
`current_weights` and `prev_weights` will reference the same buffer.

```rust
fn morphed_motion(self: &Self, render_device: &RenderDevice, pipeline_cache: &PipelineCache, model: &BindingResource, metadata: &Buffer, current_weights: &Buffer, prev_weights: &Buffer, targets: MorphTargetsResource, maybe_morph_descriptors: Option<&Buffer>) -> BindGroup
```



## bevy_pbr::render::mesh_bindings::MeshLayouts::morphed_skinned

*Function*

Creates the bind group for meshes with skins and morph targets.

```rust
fn morphed_skinned(self: &Self, render_device: &RenderDevice, pipeline_cache: &PipelineCache, model: &BindingResource, metadata: &Buffer, current_skin: &Buffer, current_weights: &Buffer, targets: MorphTargetsResource, maybe_morph_descriptors: Option<&Buffer>) -> BindGroup
```



## bevy_pbr::render::mesh_bindings::MeshLayouts::skinned

*Function*

Creates the bind group for skinned meshes with no morph targets.

```rust
fn skinned(self: &Self, render_device: &RenderDevice, pipeline_cache: &PipelineCache, model: &BindingResource, metadata: &Buffer, current_skin: &Buffer) -> BindGroup
```



## bevy_pbr::render::mesh_bindings::MeshLayouts::skinned_motion

*Function*

Creates the bind group for skinned meshes with no morph targets, with
the infrastructure to compute motion vectors.

`current_skin` is the buffer of joint matrices for this frame;
`prev_skin` is the buffer for the previous frame. The latter is used for
motion vector computation. If there is no such applicable buffer,
`current_skin` and `prev_skin` will reference the same buffer.

```rust
fn skinned_motion(self: &Self, render_device: &RenderDevice, pipeline_cache: &PipelineCache, model: &BindingResource, metadata: &Buffer, current_skin: &Buffer, prev_skin: &Buffer) -> BindGroup
```



