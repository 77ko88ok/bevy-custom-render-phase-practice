**wgpu_types > limits > Limits**

# Module: limits::Limits

## Contents

**Functions**

- [`check_limits`](#check_limits) - Compares every limits within self is within the limits given in `allowed`.
- [`check_limits_with_fail_fn`](#check_limits_with_fail_fn) - Compares every limits within self is within the limits given in `allowed`.
- [`downlevel_defaults`](#downlevel_defaults) - These default limits are guaranteed to be compatible with GLES-3.1.
- [`downlevel_webgl2_defaults`](#downlevel_webgl2_defaults) - These default limits are guaranteed to be compatible with GLES-3.0 and WebGL2

---

## wgpu_types::limits::Limits::check_limits

*Function*

Compares every limits within self is within the limits given in `allowed`.

If you need detailed information on failures, look at [`Limits::check_limits_with_fail_fn`].

```rust
fn check_limits(self: &Self, allowed: &Self) -> bool
```



## wgpu_types::limits::Limits::check_limits_with_fail_fn

*Function*

Compares every limits within self is within the limits given in `allowed`.
For an easy to use binary choice, use [`Limits::check_limits`].

If a value is not within the allowed limit, this function calls the `fail_fn`
with the:
 - limit name
 - self's limit
 - allowed's limit.

If fatal is true, a single failure bails out the comparison after a single failure.

```rust
fn check_limits_with_fail_fn<impl FnMut(&'static str, u64, u64)>(self: &Self, allowed: &Self, fatal: bool, fail_fn: impl Trait)
```



## wgpu_types::limits::Limits::downlevel_defaults

*Function*

These default limits are guaranteed to be compatible with GLES-3.1.

Those limits are as follows (different from default are marked with *):
```rust
# use wgpu_types::Limits;
assert_eq!(Limits::downlevel_defaults(), Limits {
    max_texture_dimension_1d: 2048, // *
    max_texture_dimension_2d: 2048, // *
    max_texture_dimension_3d: 256, // *
    max_texture_array_layers: 256,
    max_bind_groups: 4,
    max_bind_groups_plus_vertex_buffers: 24,
    max_bindings_per_bind_group: 1000,
    max_dynamic_uniform_buffers_per_pipeline_layout: 8,
    max_dynamic_storage_buffers_per_pipeline_layout: 4,
    max_sampled_textures_per_shader_stage: 16,
    max_samplers_per_shader_stage: 16,
    max_storage_buffers_per_shader_stage: 4, // *
    max_storage_textures_per_shader_stage: 4,
    max_uniform_buffers_per_shader_stage: 12,
    max_binding_array_elements_per_shader_stage: 0,
    max_binding_array_acceleration_structure_elements_per_shader_stage: 0,
    max_binding_array_sampler_elements_per_shader_stage: 0,
    max_uniform_buffer_binding_size: 16 << 10, // * (16 KiB)
    max_storage_buffer_binding_size: 128 << 20, // (128 MiB)
    max_vertex_buffers: 8,
    max_vertex_attributes: 16,
    max_vertex_buffer_array_stride: 2048,
    max_immediate_size: 0,
    min_uniform_buffer_offset_alignment: 256,
    min_storage_buffer_offset_alignment: 256,
    max_inter_stage_shader_variables: 15,
    max_color_attachments: 4,
    max_color_attachment_bytes_per_sample: 32,
    max_compute_workgroup_storage_size: 16352, // *
    max_compute_invocations_per_workgroup: 256,
    max_compute_workgroup_size_x: 256,
    max_compute_workgroup_size_y: 256,
    max_compute_workgroup_size_z: 64,
    max_compute_workgroups_per_dimension: 65535,
    max_buffer_size: 256 << 20, // (256 MiB)
    max_non_sampler_bindings: 1_000_000,

    max_task_workgroup_total_count: 0,
    max_task_workgroups_per_dimension: 0,
    max_mesh_workgroup_total_count: 0,
    max_mesh_workgroups_per_dimension: 0,
    max_task_invocations_per_workgroup: 0,
    max_task_invocations_per_dimension: 0,
    max_mesh_invocations_per_workgroup: 0,
    max_mesh_invocations_per_dimension: 0,
    max_task_payload_size: 0,
    max_mesh_output_vertices: 0,
    max_mesh_output_primitives: 0,
    max_mesh_output_layers: 0,
    max_mesh_multiview_view_count: 0,

    max_blas_primitive_count: 0,
    max_blas_geometry_count: 0,
    max_tlas_instance_count: 0,
    max_acceleration_structures_per_shader_stage: 0,
    max_buffers_and_acceleration_structures_per_shader_stage: 24, // * sum of storage buffers, uniform buffers and vertex buffers limits

    max_multiview_view_count: 0,

    max_ray_dispatch_count: 0,
    max_ray_recursion_depth: 0,
});
```

```rust
fn downlevel_defaults() -> Self
```



## wgpu_types::limits::Limits::downlevel_webgl2_defaults

*Function*

These default limits are guaranteed to be compatible with GLES-3.0 and WebGL2

Those limits are as follows (different from `downlevel_defaults` are marked with +,
*'s from `downlevel_defaults` shown as well.):
```rust
# use wgpu_types::Limits;
assert_eq!(Limits::downlevel_webgl2_defaults(), Limits {
    max_texture_dimension_1d: 2048, // *
    max_texture_dimension_2d: 2048, // *
    max_texture_dimension_3d: 256, // *
    max_texture_array_layers: 256,
    max_bind_groups: 4,
    max_bind_groups_plus_vertex_buffers: 24,
    max_bindings_per_bind_group: 1000,
    max_dynamic_uniform_buffers_per_pipeline_layout: 8,
    max_dynamic_storage_buffers_per_pipeline_layout: 0, // +
    max_sampled_textures_per_shader_stage: 16,
    max_samplers_per_shader_stage: 16,
    max_storage_buffers_per_shader_stage: 0, // * +
    max_storage_textures_per_shader_stage: 0, // +
    max_uniform_buffers_per_shader_stage: 11, // +
    max_binding_array_elements_per_shader_stage: 0,
    max_binding_array_acceleration_structure_elements_per_shader_stage: 0,
    max_binding_array_sampler_elements_per_shader_stage: 0,
    max_uniform_buffer_binding_size: 16 << 10, // * (16 KiB)
    max_storage_buffer_binding_size: 0, // * +
    max_vertex_buffers: 8,
    max_vertex_attributes: 16,
    max_vertex_buffer_array_stride: 255, // +
    max_immediate_size: 0,
    min_uniform_buffer_offset_alignment: 256,
    min_storage_buffer_offset_alignment: 256,
    max_inter_stage_shader_variables: 15,
    max_color_attachments: 4,
    max_color_attachment_bytes_per_sample: 32,
    max_compute_workgroup_storage_size: 0, // +
    max_compute_invocations_per_workgroup: 0, // +
    max_compute_workgroup_size_x: 0, // +
    max_compute_workgroup_size_y: 0, // +
    max_compute_workgroup_size_z: 0, // +
    max_compute_workgroups_per_dimension: 0, // +
    max_buffer_size: 256 << 20, // (256 MiB),
    max_non_sampler_bindings: 1_000_000,

    max_task_workgroup_total_count: 0,
    max_task_workgroups_per_dimension: 0,
    max_mesh_workgroup_total_count: 0,
    max_mesh_workgroups_per_dimension: 0,
    max_task_invocations_per_workgroup: 0,
    max_task_invocations_per_dimension: 0,
    max_mesh_invocations_per_workgroup: 0,
    max_mesh_invocations_per_dimension: 0,
    max_task_payload_size: 0,
    max_mesh_output_vertices: 0,
    max_mesh_output_primitives: 0,
    max_mesh_output_layers: 0,
    max_mesh_multiview_view_count: 0,

    max_blas_primitive_count: 0,
    max_blas_geometry_count: 0,
    max_tlas_instance_count: 0,
    max_acceleration_structures_per_shader_stage: 0,
    max_buffers_and_acceleration_structures_per_shader_stage: 19, // * sum of storage buffers, uniform buffers and vertex buffers limits

    max_multiview_view_count: 0,

    max_ray_dispatch_count: 0,
    max_ray_recursion_depth: 0,
});
```

```rust
fn downlevel_webgl2_defaults() -> Self
```



