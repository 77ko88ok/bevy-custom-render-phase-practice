**bevy_render > material_bind_groups > MaterialBindGroupAllocator**

# Module: material_bind_groups::MaterialBindGroupAllocator

## Contents

**Functions**

- [`allocate_prepared`](#allocate_prepared) - Places a pre-prepared bind group into a slab.
- [`allocate_unprepared`](#allocate_unprepared) - Allocates the resources within a [`BindGroupBuilder`] and returns the
- [`free`](#free) - Deallocates the material with the given binding ID.
- [`prepare_bind_groups`](#prepare_bind_groups) - Recreates any bind groups corresponding to slabs that have been modified

---

## bevy_render::material_bind_groups::MaterialBindGroupAllocator::allocate_prepared

*Function*

Places a pre-prepared bind group into a slab.

For bindless materials, the allocator internally manages the bind
groups, so calling this method will panic if this is a bindless
allocator. Only non-bindless allocators support this method.

It's generally preferred to use [`Self::allocate_unprepared`], because
that method supports both bindless and non-bindless allocators. Only use
this method if you need to prepare the bind group yourself.

```rust
fn allocate_prepared(self: & mut Self, prepared_bind_group: PreparedBindGroup, bind_group_layout: BindGroupLayoutDescriptor) -> MaterialBindingId
```



## bevy_render::material_bind_groups::MaterialBindGroupAllocator::allocate_unprepared

*Function*

Allocates the resources within a [`BindGroupBuilder`] and returns the
resulting binding ID.

This method should generally be preferred over
[`Self::allocate_prepared`], because this method supports both bindless
and non-bindless bind groups. Only use [`Self::allocate_prepared`] if
you need to prepare the bind group yourself.

```rust
fn allocate_unprepared(self: & mut Self, unprepared_bind_group: & mut BindGroupBuilder, bind_group_layout: &BindGroupLayoutDescriptor) -> MaterialBindingId
```



## bevy_render::material_bind_groups::MaterialBindGroupAllocator::free

*Function*

Deallocates the material with the given binding ID.

Any resources that are no longer referenced are removed from the slab.

```rust
fn free(self: & mut Self, material_binding_id: MaterialBindingId)
```



## bevy_render::material_bind_groups::MaterialBindGroupAllocator::prepare_bind_groups

*Function*

Recreates any bind groups corresponding to slabs that have been modified
since last calling [`MaterialBindGroupAllocator::prepare_bind_groups`].

```rust
fn prepare_bind_groups(self: & mut Self, render_device: &RenderDevice, pipeline_cache: &PipelineCache, fallback_bindless_resources: &FallbackBindlessResources, fallback_image: &FallbackImage, fallback_buffer: &FallbackBuffer, shader_buffer_assets: &RenderAssets<GpuShaderBuffer>, changed_shader_buffers: &RenderChangedShaderBuffers)
```



