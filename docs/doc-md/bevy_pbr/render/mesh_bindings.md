**bevy_pbr > render > mesh_bindings**

# Module: render::mesh_bindings

## Contents

**Structs**

- [`MeshLayouts`](#meshlayouts) - All possible [`BindGroupLayout`]s in bevy's default mesh shader (`mesh.wesl`).

---

## bevy_pbr::render::mesh_bindings::MeshLayouts

*Struct*

All possible [`BindGroupLayout`]s in bevy's default mesh shader (`mesh.wesl`).

**Fields:**
- `model_only: BindGroupLayoutDescriptor` - The mesh model uniform (transform) and nothing else.
- `lightmapped: BindGroupLayoutDescriptor` - Includes the lightmap texture and uniform.
- `skinned: BindGroupLayoutDescriptor` - Also includes the uniform for skinning
- `skinned_motion: BindGroupLayoutDescriptor` - Like [`MeshLayouts::skinned`], but includes slots for the previous
- `morphed: BindGroupLayoutDescriptor` - Also includes the uniform and [`MorphAttributes`] for morph targets.
- `morphed_motion: BindGroupLayoutDescriptor` - Like [`MeshLayouts::morphed`], but includes a slot for the previous
- `morphed_skinned: BindGroupLayoutDescriptor` - Also includes both uniforms for skinning and morph targets, also the
- `morphed_skinned_motion: BindGroupLayoutDescriptor` - Like [`MeshLayouts::morphed_skinned`], but includes slots for the

**Methods:**

- `fn new(render_device: &RenderDevice, render_adapter: &RenderAdapter) -> Self` - Prepare the layouts used by the default bevy [`Mesh`].
- `fn model_only(self: &Self, render_device: &RenderDevice, pipeline_cache: &PipelineCache, model: &BindingResource, metadata: &Buffer) -> BindGroup`
- `fn lightmapped(self: &Self, render_device: &RenderDevice, pipeline_cache: &PipelineCache, model: &BindingResource, metadata: &Buffer, lightmap_slab: &LightmapSlab, bindless_lightmaps: bool) -> BindGroup`
- `fn skinned(self: &Self, render_device: &RenderDevice, pipeline_cache: &PipelineCache, model: &BindingResource, metadata: &Buffer, current_skin: &Buffer) -> BindGroup` - Creates the bind group for skinned meshes with no morph targets.
- `fn skinned_motion(self: &Self, render_device: &RenderDevice, pipeline_cache: &PipelineCache, model: &BindingResource, metadata: &Buffer, current_skin: &Buffer, prev_skin: &Buffer) -> BindGroup` - Creates the bind group for skinned meshes with no morph targets, with
- `fn morphed(self: &Self, render_device: &RenderDevice, pipeline_cache: &PipelineCache, model: &BindingResource, metadata: &Buffer, current_weights: &Buffer, targets: MorphTargetsResource, maybe_morph_descriptors: Option<&Buffer>) -> BindGroup` - Creates the bind group for meshes with no skins but morph targets.
- `fn morphed_motion(self: &Self, render_device: &RenderDevice, pipeline_cache: &PipelineCache, model: &BindingResource, metadata: &Buffer, current_weights: &Buffer, prev_weights: &Buffer, targets: MorphTargetsResource, maybe_morph_descriptors: Option<&Buffer>) -> BindGroup` - Creates the bind group for meshes with no skins but morph targets, in
- `fn morphed_skinned(self: &Self, render_device: &RenderDevice, pipeline_cache: &PipelineCache, model: &BindingResource, metadata: &Buffer, current_skin: &Buffer, current_weights: &Buffer, targets: MorphTargetsResource, maybe_morph_descriptors: Option<&Buffer>) -> BindGroup` - Creates the bind group for meshes with skins and morph targets.
- `fn morphed_skinned_motion(self: &Self, render_device: &RenderDevice, pipeline_cache: &PipelineCache, model: &BindingResource, metadata: &Buffer, current_skin: &Buffer, current_weights: &Buffer, targets: MorphTargetsResource, prev_skin: &Buffer, prev_weights: &Buffer, morph_descriptors: Option<&Buffer>) -> BindGroup` - Creates the bind group for meshes with skins and morph targets, in

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



