**wgpu_types > limits**

# Module: limits

## Contents

**Structs**

- [`DownlevelCapabilities`](#downlevelcapabilities) - Lists various ways the underlying platform does not conform to the WebGPU standard.
- [`DownlevelFlags`](#downlevelflags) - Binary flags listing features that may or may not be present on downlevel adapters.
- [`DownlevelLimits`](#downlevellimits) - Represents the sets of additional limits on an adapter,
- [`Limits`](#limits) - Represents the sets of limits an adapter/device supports.

**Enums**

- [`ShaderModel`](#shadermodel) - Collections of shader features a device supports if they support less than WebGPU normally allows.

---

## wgpu_types::limits::DownlevelCapabilities

*Struct*

Lists various ways the underlying platform does not conform to the WebGPU standard.

**Fields:**
- `flags: DownlevelFlags` - Combined boolean flags.
- `limits: DownlevelLimits` - Additional limits
- `shader_model: ShaderModel` - Which collections of features shaders support. Defined in terms of D3D's shader models.

**Methods:**

- `fn is_webgpu_compliant(self: &Self) -> bool` - Returns true if the underlying platform offers complete support of the baseline WebGPU standard.

**Traits:** Eq

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## wgpu_types::limits::DownlevelFlags

*Struct*

Binary flags listing features that may or may not be present on downlevel adapters.

A downlevel adapter is a GPU adapter that wgpu supports, but with potentially limited
features, due to the lack of hardware feature support.

Flags that are **not** present for a downlevel adapter or device usually indicates
non-compliance with the WebGPU specification, but not always.

You can check whether a set of flags is compliant through the
[`DownlevelCapabilities::is_webgpu_compliant()`] function.

**Tuple Struct**: `()`

**Methods:**

- `fn compliant() -> Self` - All flags that indicate if the backend is WebGPU compliant
- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u32` - Get the underlying bits value.
- `fn from_bits(bits: u32) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u32) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<DownlevelFlags>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<DownlevelFlags>` - Yield a set of contained named flags values.

**Traits:** PublicFlags, Copy, Eq

**Trait Implementations:**

- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> DownlevelFlags`
  - `fn all_named() -> DownlevelFlags`
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: DownlevelFlags) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.



## wgpu_types::limits::DownlevelLimits

*Struct*

Represents the sets of additional limits on an adapter,
which take place when running on downlevel backends.

**Traits:** Eq

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu_types::limits::Limits

*Struct*

Represents the sets of limits an adapter/device supports.

We provide three different defaults.
- [`Limits::downlevel_defaults()`]. This is a set of limits that is guaranteed to work on almost
  all backends, including the "downlevel" OpenGL backend, but excluding WebGL2. For
  most applications we recommend using these limits, assuming they are high enough for your
  application, and you do not intend to support WebGL.
- [`Limits::downlevel_webgl2_defaults()`] This is a set of limits that is lower even than the
  [`downlevel_defaults()`], configured to be low enough to support running in the browser using
  WebGL2.
- [`Limits::default()`]. This is the set of limits that is guaranteed to work on all modern
  backends and is guaranteed to be supported by WebGPU. Applications needing more modern
  features can use this as a reasonable set of limits if they are targeting only desktop and
  modern mobile devices.

We recommend starting with the most restrictive limits you can and manually increasing the
limits you need boosted. This will let you stay running on all hardware that supports the limits
you need.

Limits "better" than the default must be supported by the adapter and requested when requesting
a device. If limits "better" than the adapter supports are requested, requesting a device will
panic. Once a device is requested, you may only use resources up to the limits requested _even_
if the adapter supports "better" limits.

Requesting limits that are "better" than you need may cause performance to decrease because the
implementation needs to support more than is needed. You should ideally only request exactly
what you need.

Corresponds to [WebGPU `GPUSupportedLimits`](
https://gpuweb.github.io/gpuweb/#gpusupportedlimits).

[`downlevel_defaults()`]: Limits::downlevel_defaults

**Fields:**
- `max_texture_dimension_1d: u32` - Maximum allowed value for the `size.width` of a texture created with `TextureDimension::D1`.
- `max_texture_dimension_2d: u32` - Maximum allowed value for the `size.width` and `size.height` of a texture created with `TextureDimension::D2`.
- `max_texture_dimension_3d: u32` - Maximum allowed value for the `size.width`, `size.height`, and `size.depth_or_array_layers`
- `max_texture_array_layers: u32` - Maximum allowed value for the `size.depth_or_array_layers` of a texture created with `TextureDimension::D2`.
- `max_bind_groups: u32` - Amount of bind groups that can be attached to a pipeline at the same time. Defaults to 4. Higher is "better".
- `max_bind_groups_plus_vertex_buffers: u32` - The maximum number of bind group and vertex buffer slots used simultaneously, counting any empty slots below the highest index.
- `max_bindings_per_bind_group: u32` - Maximum binding index allowed in `create_bind_group_layout`. Defaults to 1000. Higher is "better".
- `max_dynamic_uniform_buffers_per_pipeline_layout: u32` - Amount of uniform buffer bindings that can be dynamic in a single pipeline. Defaults to 8. Higher is "better".
- `max_dynamic_storage_buffers_per_pipeline_layout: u32` - Amount of storage buffer bindings that can be dynamic in a single pipeline. Defaults to 4. Higher is "better".
- `max_sampled_textures_per_shader_stage: u32` - Amount of sampled textures visible in a single shader stage. Defaults to 16. Higher is "better".
- `max_samplers_per_shader_stage: u32` - Amount of samplers visible in a single shader stage. Defaults to 16. Higher is "better".
- `max_storage_buffers_per_shader_stage: u32` - Amount of storage buffers visible in a single shader stage. Defaults to 8. Higher is "better".
- `max_storage_textures_per_shader_stage: u32` - Amount of storage textures visible in a single shader stage. Defaults to 4. Higher is "better".
- `max_uniform_buffers_per_shader_stage: u32` - Amount of uniform buffers visible in a single shader stage. Defaults to 12. Higher is "better".
- `max_binding_array_elements_per_shader_stage: u32` - Amount of individual resources within binding arrays that can be accessed in a single shader stage. Applies
- `max_binding_array_acceleration_structure_elements_per_shader_stage: u32` - Amount of individual acceleration structures within binding arrays that can be accessed in a single shader stage.
- `max_binding_array_sampler_elements_per_shader_stage: u32` - Amount of individual samplers within binding arrays that can be accessed in a single shader stage.
- `max_uniform_buffer_binding_size: u64` - Maximum size in bytes of a binding to a uniform buffer. Defaults to 64 KiB. Higher is "better".
- `max_storage_buffer_binding_size: u64` - Maximum size in bytes of a binding to a storage buffer. Defaults to 128 MiB. Higher is "better".
- `max_vertex_buffers: u32` - Maximum length of `VertexState::buffers` when creating a `RenderPipeline`.
- `max_buffer_size: u64` - A limit above which buffer allocations are guaranteed to fail.
- `max_vertex_attributes: u32` - Maximum length of `VertexBufferLayout::attributes`, summed over all `VertexState::buffers`,
- `max_vertex_buffer_array_stride: u32` - Maximum value for `VertexBufferLayout::array_stride` when creating a `RenderPipeline`.
- `max_inter_stage_shader_variables: u32` - Maximum value for the number of input or output variables for inter-stage communication
- `min_uniform_buffer_offset_alignment: u32` - Required `BufferBindingType::Uniform` alignment for `BufferBinding::offset`
- `min_storage_buffer_offset_alignment: u32` - Required `BufferBindingType::Storage` alignment for `BufferBinding::offset`
- `max_color_attachments: u32` - The maximum allowed number of color attachments.
- `max_color_attachment_bytes_per_sample: u32` - The maximum number of bytes necessary to hold one sample (pixel or subpixel) of render
- `max_compute_workgroup_storage_size: u32` - Maximum number of bytes used for workgroup memory in a compute entry point. Defaults to
- `max_compute_invocations_per_workgroup: u32` - Maximum value of the product of the `workgroup_size` dimensions for a compute entry-point.
- `max_compute_workgroup_size_x: u32` - The maximum value of the `workgroup_size` X dimension for a compute stage `ShaderModule` entry-point.
- `max_compute_workgroup_size_y: u32` - The maximum value of the `workgroup_size` Y dimension for a compute stage `ShaderModule` entry-point.
- `max_compute_workgroup_size_z: u32` - The maximum value of the `workgroup_size` Z dimension for a compute stage `ShaderModule` entry-point.
- `max_compute_workgroups_per_dimension: u32` - The maximum value for each dimension of a `ComputePass::dispatch_workgroups(x, y, z)` operation.
- `max_immediate_size: u32` - Amount of storage available for immediates in bytes. Defaults to 0. Higher is "better".
- `max_non_sampler_bindings: u32` - Maximum number of live non-sampler bindings.
- `max_task_workgroup_total_count: u32` - The maximum total value for a `RenderPass::draw_mesh_tasks(x, y, z)` call on a mesh pipeline with a task shader.
- `max_task_workgroups_per_dimension: u32` - The maximum value for each dimension of a `RenderPass::draw_mesh_tasks(x, y, z)` call on a mesh pipeline with a task shader.
- `max_mesh_workgroup_total_count: u32` - The maximum product of arguments of a `RenderPass::draw_mesh_tasks(x, y, z)` operation on a mesh shader pipeline
- `max_mesh_workgroups_per_dimension: u32` - The maximum value for each dimension of a `RenderPass::draw_mesh_tasks(x, y, z)` operation on a mesh shader pipeline
- `max_task_invocations_per_workgroup: u32` - Maximum total number of invocations, or threads, per task shader workgroup. Higher is "better".
- `max_task_invocations_per_dimension: u32` - The maximum value for each dimension of a task shader's workgroup size. Higher is "better".
- `max_mesh_invocations_per_workgroup: u32` - Maximum total number of invocations, or threads, per mesh shader workgroup. Higher is "better".
- `max_mesh_invocations_per_dimension: u32` - The maximum value for each dimension of a mesh shader's workgroup size. Higher is "better".
- `max_task_payload_size: u32` - The maximum size of the payload passed from task to mesh shader. Higher is "better".
- `max_mesh_output_vertices: u32` - The maximum number of vertices that a mesh shader may output. Higher is "better".
- `max_mesh_output_primitives: u32` - The maximum number of primitives that a mesh shader may output. Higher is "better".
- `max_mesh_output_layers: u32` - The maximum number of layers that can be output from a mesh shader. Higher is "better".
- `max_mesh_multiview_view_count: u32` - The maximum number of views that can be used by a mesh shader in multiview rendering.
- `max_blas_primitive_count: u32` - The maximum number of primitive (ex: triangles, aabbs) a BLAS is allowed to have. Requesting
- `max_blas_geometry_count: u32` - The maximum number of geometry descriptors a BLAS is allowed to have. Requesting
- `max_tlas_instance_count: u32` - The maximum number of instances a TLAS is allowed to have. Requesting more than 0 during
- `max_acceleration_structures_per_shader_stage: u32` - The maximum number of acceleration structures allowed to be used in a shader stage.
- `max_buffers_and_acceleration_structures_per_shader_stage: u32` - The combined number of buffers (storage and uniform), vertex buffers, and acceleration
- `max_multiview_view_count: u32` - The maximum number of views that can be used in multiview rendering
- `max_ray_dispatch_count: u32` - The maximum total number (`x*y*z`) of rays able to be dispatched by a trace rays call in a ray
- `max_ray_recursion_depth: u32` - The maximum number that one can pass into a ray tracing pipeline creation to be the maximum ray

**Methods:**

- `fn defaults() -> Self` - These default limits are guaranteed to work on all modern
- `fn downlevel_defaults() -> Self` - These default limits are guaranteed to be compatible with GLES-3.1.
- `fn downlevel_webgl2_defaults() -> Self` - These default limits are guaranteed to be compatible with GLES-3.0 and WebGL2
- `fn unlimited() -> Self` - Sets each limit to `i32::MAX` (or 1, in the case of lower-is-better limits).
- `fn using_resolution(self: Self, other: Self) -> Self` - Modify the current limits to use the resolution limits of the other.
- `fn using_alignment(self: Self, other: Self) -> Self` - Modify the current limits to use the buffer alignment limits of the adapter.
- `fn using_minimum_supported_acceleration_structure_values(self: Self) -> Self` - The minimum guaranteed limits for acceleration structures if you enable [`Features::EXPERIMENTAL_RAY_QUERY`]
- `fn using_acceleration_structure_values(self: Self, other: Self) -> Self` - Modify the current limits to use the acceleration structure limits of `other` (`other` could
- `fn using_minimum_supported_ray_tracing_pipeline_values(self: Self) -> Self` - The minimum guaranteed limits for acceleration structures if you enable [`Features::EXPERIMENTAL_RAY_TRACING_PIPELINES`]
- `fn using_recommended_minimum_mesh_shader_values(self: Self) -> Self` - The recommended minimum limits for mesh shaders if you enable [`Features::EXPERIMENTAL_MESH_SHADER`]
- `fn check_limits(self: &Self, allowed: &Self) -> bool` - Compares every limits within self is within the limits given in `allowed`.
- `fn check_limits_with_fail_fn<impl FnMut(&'static str, u64, u64)>(self: &Self, allowed: &Self, fatal: bool, fail_fn: impl Trait)` - Compares every limits within self is within the limits given in `allowed`.
- `fn or_better_values_from(self: Self, other: &Self) -> Self` - For each limit in `other` that is better than the value in `self`,
- `fn or_worse_values_from(self: Self, other: &Self) -> Self` - For each limit in `other` that is worse than the value in `self`,
- `fn zero_native_only(self: & mut Self)` - Sets all native-only limits to zero, except for `max_non_sampler_bindings`.

**Traits:** Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## wgpu_types::limits::ShaderModel

*Enum*

Collections of shader features a device supports if they support less than WebGPU normally allows.

**Variants:**
- `Sm2` - Extremely limited shaders, including a total instruction limit.
- `Sm4` - Missing minor features and storage images.
- `Sm5` - WebGPU supports shader module 5.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



