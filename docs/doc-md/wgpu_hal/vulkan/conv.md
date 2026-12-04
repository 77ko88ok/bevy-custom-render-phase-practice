**wgpu_hal > vulkan > conv**

# Module: vulkan::conv

## Contents

**Functions**

- [`derive_image_layout`](#derive_image_layout)
- [`map_acceleration_structure_build_mode`](#map_acceleration_structure_build_mode)
- [`map_acceleration_structure_flags`](#map_acceleration_structure_flags)
- [`map_acceleration_structure_format`](#map_acceleration_structure_format)
- [`map_acceleration_structure_geometry_flags`](#map_acceleration_structure_geometry_flags)
- [`map_acceleration_structure_usage_to_barrier`](#map_acceleration_structure_usage_to_barrier)
- [`map_address_mode`](#map_address_mode)
- [`map_aspects`](#map_aspects)
- [`map_attachment_ops`](#map_attachment_ops)
- [`map_binding_type`](#map_binding_type)
- [`map_blend_component`](#map_blend_component)
- [`map_border_color`](#map_border_color)
- [`map_buffer_usage`](#map_buffer_usage)
- [`map_buffer_usage_to_barrier`](#map_buffer_usage_to_barrier)
- [`map_comparison`](#map_comparison)
- [`map_composite_alpha_mode`](#map_composite_alpha_mode)
- [`map_copy_extent`](#map_copy_extent)
- [`map_cull_face`](#map_cull_face)
- [`map_filter_mode`](#map_filter_mode)
- [`map_front_face`](#map_front_face)
- [`map_index_format`](#map_index_format)
- [`map_mip_filter_mode`](#map_mip_filter_mode)
- [`map_pipeline_statistics`](#map_pipeline_statistics)
- [`map_polygon_mode`](#map_polygon_mode)
- [`map_present_mode`](#map_present_mode)
- [`map_shader_stage`](#map_shader_stage)
- [`map_stencil_face`](#map_stencil_face)
- [`map_stencil_op`](#map_stencil_op)
- [`map_subresource_layers`](#map_subresource_layers)
- [`map_subresource_range`](#map_subresource_range)
- [`map_surface_color_space`](#map_surface_color_space)
- [`map_texture_dimension`](#map_texture_dimension)
- [`map_texture_usage`](#map_texture_usage)
- [`map_texture_usage_to_barrier`](#map_texture_usage_to_barrier)
- [`map_topology`](#map_topology)
- [`map_vertex_format`](#map_vertex_format)
- [`map_view_dimension`](#map_view_dimension)
- [`map_vk_color_space`](#map_vk_color_space)
- [`map_vk_composite_alpha`](#map_vk_composite_alpha)
- [`map_vk_image_usage`](#map_vk_image_usage)
- [`map_vk_present_mode`](#map_vk_present_mode)
- [`map_vk_surface_formats`](#map_vk_surface_formats)

---

## wgpu_hal::vulkan::conv::derive_image_layout

*Function*

```rust
fn derive_image_layout(usage: wgt::TextureUses, format: wgt::TextureFormat) -> vk::ImageLayout
```



## wgpu_hal::vulkan::conv::map_acceleration_structure_build_mode

*Function*

```rust
fn map_acceleration_structure_build_mode(format: crate::AccelerationStructureBuildMode) -> vk::BuildAccelerationStructureModeKHR
```



## wgpu_hal::vulkan::conv::map_acceleration_structure_flags

*Function*

```rust
fn map_acceleration_structure_flags(flags: crate::AccelerationStructureBuildFlags) -> vk::BuildAccelerationStructureFlagsKHR
```



## wgpu_hal::vulkan::conv::map_acceleration_structure_format

*Function*

```rust
fn map_acceleration_structure_format(format: crate::AccelerationStructureFormat) -> vk::AccelerationStructureTypeKHR
```



## wgpu_hal::vulkan::conv::map_acceleration_structure_geometry_flags

*Function*

```rust
fn map_acceleration_structure_geometry_flags(flags: crate::AccelerationStructureGeometryFlags) -> vk::GeometryFlagsKHR
```



## wgpu_hal::vulkan::conv::map_acceleration_structure_usage_to_barrier

*Function*

```rust
fn map_acceleration_structure_usage_to_barrier(usage: crate::AccelerationStructureUses, features: wgt::Features) -> (vk::PipelineStageFlags, vk::AccessFlags)
```



## wgpu_hal::vulkan::conv::map_address_mode

*Function*

```rust
fn map_address_mode(mode: wgt::AddressMode) -> vk::SamplerAddressMode
```



## wgpu_hal::vulkan::conv::map_aspects

*Function*

```rust
fn map_aspects(aspects: crate::FormatAspects) -> vk::ImageAspectFlags
```



## wgpu_hal::vulkan::conv::map_attachment_ops

*Function*

```rust
fn map_attachment_ops(op: crate::AttachmentOps) -> (vk::AttachmentLoadOp, vk::AttachmentStoreOp)
```



## wgpu_hal::vulkan::conv::map_binding_type

*Function*

```rust
fn map_binding_type(ty: wgt::BindingType) -> vk::DescriptorType
```



## wgpu_hal::vulkan::conv::map_blend_component

*Function*

```rust
fn map_blend_component(component: &wgt::BlendComponent) -> (vk::BlendOp, vk::BlendFactor, vk::BlendFactor)
```



## wgpu_hal::vulkan::conv::map_border_color

*Function*

```rust
fn map_border_color(border_color: wgt::SamplerBorderColor) -> vk::BorderColor
```



## wgpu_hal::vulkan::conv::map_buffer_usage

*Function*

```rust
fn map_buffer_usage(usage: wgt::BufferUses) -> vk::BufferUsageFlags
```



## wgpu_hal::vulkan::conv::map_buffer_usage_to_barrier

*Function*

```rust
fn map_buffer_usage_to_barrier(usage: wgt::BufferUses) -> (vk::PipelineStageFlags, vk::AccessFlags)
```



## wgpu_hal::vulkan::conv::map_comparison

*Function*

```rust
fn map_comparison(fun: wgt::CompareFunction) -> vk::CompareOp
```



## wgpu_hal::vulkan::conv::map_composite_alpha_mode

*Function*

```rust
fn map_composite_alpha_mode(mode: wgt::CompositeAlphaMode) -> vk::CompositeAlphaFlagsKHR
```



## wgpu_hal::vulkan::conv::map_copy_extent

*Function*

```rust
fn map_copy_extent(extent: &crate::CopyExtent) -> vk::Extent3D
```



## wgpu_hal::vulkan::conv::map_cull_face

*Function*

```rust
fn map_cull_face(face: wgt::Face) -> vk::CullModeFlags
```



## wgpu_hal::vulkan::conv::map_filter_mode

*Function*

```rust
fn map_filter_mode(mode: wgt::FilterMode) -> vk::Filter
```



## wgpu_hal::vulkan::conv::map_front_face

*Function*

```rust
fn map_front_face(front_face: wgt::FrontFace) -> vk::FrontFace
```



## wgpu_hal::vulkan::conv::map_index_format

*Function*

```rust
fn map_index_format(index_format: wgt::IndexFormat) -> vk::IndexType
```



## wgpu_hal::vulkan::conv::map_mip_filter_mode

*Function*

```rust
fn map_mip_filter_mode(mode: wgt::MipmapFilterMode) -> vk::SamplerMipmapMode
```



## wgpu_hal::vulkan::conv::map_pipeline_statistics

*Function*

```rust
fn map_pipeline_statistics(types: wgt::PipelineStatisticsTypes) -> vk::QueryPipelineStatisticFlags
```



## wgpu_hal::vulkan::conv::map_polygon_mode

*Function*

```rust
fn map_polygon_mode(mode: wgt::PolygonMode) -> vk::PolygonMode
```



## wgpu_hal::vulkan::conv::map_present_mode

*Function*

```rust
fn map_present_mode(mode: wgt::PresentMode) -> vk::PresentModeKHR
```



## wgpu_hal::vulkan::conv::map_shader_stage

*Function*

```rust
fn map_shader_stage(stage: wgt::ShaderStages) -> vk::ShaderStageFlags
```



## wgpu_hal::vulkan::conv::map_stencil_face

*Function*

```rust
fn map_stencil_face(face: &wgt::StencilFaceState, compare_mask: u32, write_mask: u32) -> vk::StencilOpState
```



## wgpu_hal::vulkan::conv::map_stencil_op

*Function*

```rust
fn map_stencil_op(op: wgt::StencilOperation) -> vk::StencilOp
```



## wgpu_hal::vulkan::conv::map_subresource_layers

*Function*

```rust
fn map_subresource_layers(base: &crate::TextureCopyBase) -> (vk::ImageSubresourceLayers, vk::Offset3D)
```



## wgpu_hal::vulkan::conv::map_subresource_range

*Function*

```rust
fn map_subresource_range(range: &wgt::ImageSubresourceRange, format: wgt::TextureFormat) -> vk::ImageSubresourceRange
```



## wgpu_hal::vulkan::conv::map_surface_color_space

*Function*

```rust
fn map_surface_color_space(color_space: wgt::SurfaceColorSpace) -> vk::ColorSpaceKHR
```



## wgpu_hal::vulkan::conv::map_texture_dimension

*Function*

```rust
fn map_texture_dimension(dim: wgt::TextureDimension) -> vk::ImageType
```



## wgpu_hal::vulkan::conv::map_texture_usage

*Function*

```rust
fn map_texture_usage(usage: wgt::TextureUses) -> vk::ImageUsageFlags
```



## wgpu_hal::vulkan::conv::map_texture_usage_to_barrier

*Function*

```rust
fn map_texture_usage_to_barrier(usage: wgt::TextureUses) -> (vk::PipelineStageFlags, vk::AccessFlags)
```



## wgpu_hal::vulkan::conv::map_topology

*Function*

```rust
fn map_topology(topology: wgt::PrimitiveTopology) -> vk::PrimitiveTopology
```



## wgpu_hal::vulkan::conv::map_vertex_format

*Function*

```rust
fn map_vertex_format(vertex_format: wgt::VertexFormat) -> vk::Format
```



## wgpu_hal::vulkan::conv::map_view_dimension

*Function*

```rust
fn map_view_dimension(dim: wgt::TextureViewDimension) -> vk::ImageViewType
```



## wgpu_hal::vulkan::conv::map_vk_color_space

*Function*

```rust
fn map_vk_color_space(color_space: vk::ColorSpaceKHR) -> Option<wgt::SurfaceColorSpace>
```



## wgpu_hal::vulkan::conv::map_vk_composite_alpha

*Function*

```rust
fn map_vk_composite_alpha(flags: vk::CompositeAlphaFlagsKHR) -> alloc::vec::Vec<wgt::CompositeAlphaMode>
```



## wgpu_hal::vulkan::conv::map_vk_image_usage

*Function*

```rust
fn map_vk_image_usage(usage: vk::ImageUsageFlags) -> wgt::TextureUses
```



## wgpu_hal::vulkan::conv::map_vk_present_mode

*Function*

```rust
fn map_vk_present_mode(mode: vk::PresentModeKHR) -> Option<wgt::PresentMode>
```



## wgpu_hal::vulkan::conv::map_vk_surface_formats

*Function*

```rust
fn map_vk_surface_formats(sf: vk::SurfaceFormatKHR) -> Option<(wgt::TextureFormat, wgt::SurfaceColorSpace)>
```



