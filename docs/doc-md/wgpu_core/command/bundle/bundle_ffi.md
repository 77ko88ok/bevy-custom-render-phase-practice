**wgpu_core > command > bundle > bundle_ffi**

# Module: command::bundle::bundle_ffi

## Contents

**Functions**

- [`wgpu_render_bundle_draw`](#wgpu_render_bundle_draw)
- [`wgpu_render_bundle_draw_indexed`](#wgpu_render_bundle_draw_indexed)
- [`wgpu_render_bundle_draw_indexed_indirect`](#wgpu_render_bundle_draw_indexed_indirect)
- [`wgpu_render_bundle_draw_indirect`](#wgpu_render_bundle_draw_indirect)
- [`wgpu_render_bundle_insert_debug_marker`](#wgpu_render_bundle_insert_debug_marker) - # Safety
- [`wgpu_render_bundle_pop_debug_group`](#wgpu_render_bundle_pop_debug_group)
- [`wgpu_render_bundle_push_debug_group`](#wgpu_render_bundle_push_debug_group) - # Safety
- [`wgpu_render_bundle_set_bind_group`](#wgpu_render_bundle_set_bind_group) - # Safety
- [`wgpu_render_bundle_set_immediates`](#wgpu_render_bundle_set_immediates) - # Safety
- [`wgpu_render_bundle_set_index_buffer`](#wgpu_render_bundle_set_index_buffer)
- [`wgpu_render_bundle_set_pipeline`](#wgpu_render_bundle_set_pipeline)
- [`wgpu_render_bundle_set_vertex_buffer`](#wgpu_render_bundle_set_vertex_buffer)

---

## wgpu_core::command::bundle::bundle_ffi::wgpu_render_bundle_draw

*Function*

```rust
fn wgpu_render_bundle_draw(bundle: & mut super::RenderBundleEncoder, vertex_count: u32, instance_count: u32, first_vertex: u32, first_instance: u32)
```



## wgpu_core::command::bundle::bundle_ffi::wgpu_render_bundle_draw_indexed

*Function*

```rust
fn wgpu_render_bundle_draw_indexed(bundle: & mut super::RenderBundleEncoder, index_count: u32, instance_count: u32, first_index: u32, base_vertex: i32, first_instance: u32)
```



## wgpu_core::command::bundle::bundle_ffi::wgpu_render_bundle_draw_indexed_indirect

*Function*

```rust
fn wgpu_render_bundle_draw_indexed_indirect(bundle: & mut super::RenderBundleEncoder, buffer_id: id::BufferId, offset: wgt::BufferAddress)
```



## wgpu_core::command::bundle::bundle_ffi::wgpu_render_bundle_draw_indirect

*Function*

```rust
fn wgpu_render_bundle_draw_indirect(bundle: & mut super::RenderBundleEncoder, buffer_id: id::BufferId, offset: wgt::BufferAddress)
```



## wgpu_core::command::bundle::bundle_ffi::wgpu_render_bundle_insert_debug_marker

*Function*

# Safety

This function is unsafe as there is no guarantee that the given `label`
is a valid null-terminated string.

```rust
fn wgpu_render_bundle_insert_debug_marker(_bundle: & mut super::RenderBundleEncoder, _label: crate::RawString)
```



## wgpu_core::command::bundle::bundle_ffi::wgpu_render_bundle_pop_debug_group

*Function*

```rust
fn wgpu_render_bundle_pop_debug_group(_bundle: & mut super::RenderBundleEncoder)
```



## wgpu_core::command::bundle::bundle_ffi::wgpu_render_bundle_push_debug_group

*Function*

# Safety

This function is unsafe as there is no guarantee that the given `label`
is a valid null-terminated string.

```rust
fn wgpu_render_bundle_push_debug_group(_bundle: & mut super::RenderBundleEncoder, _label: crate::RawString)
```



## wgpu_core::command::bundle::bundle_ffi::wgpu_render_bundle_set_bind_group

*Function*

# Safety

This function is unsafe as there is no guarantee that the given pointer is
valid for `offset_length` elements.

```rust
fn wgpu_render_bundle_set_bind_group(bundle: & mut super::RenderBundleEncoder, index: u32, bind_group_id: Option<id::BindGroupId>, offsets: *const wgt::DynamicOffset, offset_length: usize)
```



## wgpu_core::command::bundle::bundle_ffi::wgpu_render_bundle_set_immediates

*Function*

# Safety

This function is unsafe as there is no guarantee that the given pointer is
valid for `data` elements.

```rust
fn wgpu_render_bundle_set_immediates(pass: & mut super::RenderBundleEncoder, offset: u32, size_bytes: u32, data: *const u8)
```



## wgpu_core::command::bundle::bundle_ffi::wgpu_render_bundle_set_index_buffer

*Function*

```rust
fn wgpu_render_bundle_set_index_buffer(encoder: & mut super::RenderBundleEncoder, buffer: id::BufferId, index_format: wgt::IndexFormat, offset: wgt::BufferAddress, size: Option<wgt::BufferSize>)
```



## wgpu_core::command::bundle::bundle_ffi::wgpu_render_bundle_set_pipeline

*Function*

```rust
fn wgpu_render_bundle_set_pipeline(bundle: & mut super::RenderBundleEncoder, pipeline_id: id::RenderPipelineId)
```



## wgpu_core::command::bundle::bundle_ffi::wgpu_render_bundle_set_vertex_buffer

*Function*

```rust
fn wgpu_render_bundle_set_vertex_buffer(bundle: & mut super::RenderBundleEncoder, slot: u32, buffer_id: Option<id::BufferId>, offset: wgt::BufferAddress, size: Option<wgt::BufferSize>)
```



