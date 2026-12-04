**ash > extensions_generated > ext > shader_object**

# Module: extensions_generated::ext::shader_object

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_shader_object device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_shader_object device-level function pointers

---

## ash::extensions_generated::ext::shader_object::Device

*Struct*

VK_EXT_shader_object device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn create_shaders(self: &Self, create_infos: &[vk::ShaderCreateInfoEXT], allocator: Option<&vk::AllocationCallbacks>) -> Result<Vec<vk::ShaderEXT>, (Vec<vk::ShaderEXT>, vk::Result)>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateShadersEXT.html>
- `fn destroy_shader(self: &Self, shader: vk::ShaderEXT, allocator: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyShaderEXT.html>
- `fn get_shader_binary_data(self: &Self, shader: vk::ShaderEXT) -> VkResult<Vec<u8>>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetShaderBinaryDataEXT.html>
- `fn cmd_bind_shaders(self: &Self, command_buffer: vk::CommandBuffer, stages: &[vk::ShaderStageFlags], shaders: &[vk::ShaderEXT])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdBindShadersEXT.html>
- `fn cmd_set_vertex_input(self: &Self, command_buffer: vk::CommandBuffer, vertex_binding_descriptions: &[vk::VertexInputBindingDescription2EXT], vertex_attribute_descriptions: &[vk::VertexInputAttributeDescription2EXT])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetVertexInputEXT.html>
- `fn cmd_set_cull_mode(self: &Self, command_buffer: vk::CommandBuffer, cull_mode: vk::CullModeFlags)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetCullModeEXT.html>
- `fn cmd_set_front_face(self: &Self, command_buffer: vk::CommandBuffer, front_face: vk::FrontFace)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetFrontFaceEXT.html>
- `fn cmd_set_primitive_topology(self: &Self, command_buffer: vk::CommandBuffer, primitive_topology: vk::PrimitiveTopology)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetPrimitiveTopologyEXT.html>
- `fn cmd_set_viewport_with_count(self: &Self, command_buffer: vk::CommandBuffer, viewports: &[vk::Viewport])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetViewportWithCountEXT.html>
- `fn cmd_set_scissor_with_count(self: &Self, command_buffer: vk::CommandBuffer, scissors: &[vk::Rect2D])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetScissorWithCountEXT.html>
- `fn cmd_bind_vertex_buffers2(self: &Self, command_buffer: vk::CommandBuffer, first_binding: u32, buffers: &[vk::Buffer], offsets: &[vk::DeviceSize], sizes: Option<&[vk::DeviceSize]>, strides: Option<&[vk::DeviceSize]>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdBindVertexBuffers2EXT.html>
- `fn cmd_set_depth_test_enable(self: &Self, command_buffer: vk::CommandBuffer, depth_test_enable: bool)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetDepthTestEnableEXT.html>
- `fn cmd_set_depth_write_enable(self: &Self, command_buffer: vk::CommandBuffer, depth_write_enable: bool)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetDepthWriteEnableEXT.html>
- `fn cmd_set_depth_compare_op(self: &Self, command_buffer: vk::CommandBuffer, depth_compare_op: vk::CompareOp)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetDepthCompareOpEXT.html>
- `fn cmd_set_depth_bounds_test_enable(self: &Self, command_buffer: vk::CommandBuffer, depth_bounds_test_enable: bool)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetDepthBoundsTestEnableEXT.html>
- `fn cmd_set_stencil_test_enable(self: &Self, command_buffer: vk::CommandBuffer, stencil_test_enable: bool)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetStencilTestEnableEXT.html>
- `fn cmd_set_stencil_op(self: &Self, command_buffer: vk::CommandBuffer, face_mask: vk::StencilFaceFlags, fail_op: vk::StencilOp, pass_op: vk::StencilOp, depth_fail_op: vk::StencilOp, compare_op: vk::CompareOp)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetStencilOpEXT.html>
- `fn cmd_set_patch_control_points(self: &Self, command_buffer: vk::CommandBuffer, patch_control_points: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetPatchControlPointsEXT.html>
- `fn cmd_set_rasterizer_discard_enable(self: &Self, command_buffer: vk::CommandBuffer, rasterizer_discard_enable: bool)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetRasterizerDiscardEnableEXT.html>
- `fn cmd_set_depth_bias_enable(self: &Self, command_buffer: vk::CommandBuffer, depth_bias_enable: bool)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetDepthBiasEnableEXT.html>
- `fn cmd_set_logic_op(self: &Self, command_buffer: vk::CommandBuffer, logic_op: vk::LogicOp)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetLogicOpEXT.html>
- `fn cmd_set_primitive_restart_enable(self: &Self, command_buffer: vk::CommandBuffer, primitive_restart_enable: bool)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetPrimitiveRestartEnableEXT.html>
- `fn cmd_set_tessellation_domain_origin(self: &Self, command_buffer: vk::CommandBuffer, domain_origin: vk::TessellationDomainOrigin)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetTessellationDomainOriginEXT.html>
- `fn cmd_set_depth_clamp_enable(self: &Self, command_buffer: vk::CommandBuffer, depth_clamp_enable: bool)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetDepthClampEnableEXT.html>
- `fn cmd_set_polygon_mode(self: &Self, command_buffer: vk::CommandBuffer, polygon_mode: vk::PolygonMode)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetPolygonModeEXT.html>
- `fn cmd_set_rasterization_samples(self: &Self, command_buffer: vk::CommandBuffer, rasterization_samples: vk::SampleCountFlags)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetRasterizationSamplesEXT.html>
- `fn cmd_set_sample_mask(self: &Self, command_buffer: vk::CommandBuffer, samples: vk::SampleCountFlags, sample_mask: &[vk::SampleMask])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetSampleMaskEXT.html>
- `fn cmd_set_alpha_to_coverage_enable(self: &Self, command_buffer: vk::CommandBuffer, alpha_to_coverage_enable: bool)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetAlphaToCoverageEnableEXT.html>
- `fn cmd_set_alpha_to_one_enable(self: &Self, command_buffer: vk::CommandBuffer, alpha_to_one_enable: bool)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetAlphaToOneEnableEXT.html>
- `fn cmd_set_logic_op_enable(self: &Self, command_buffer: vk::CommandBuffer, logic_op_enable: bool)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetLogicOpEnableEXT.html>
- `fn cmd_set_color_blend_enable(self: &Self, command_buffer: vk::CommandBuffer, first_attachment: u32, color_blend_enables: &[vk::Bool32])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetColorBlendEnableEXT.html>
- `fn cmd_set_color_blend_equation(self: &Self, command_buffer: vk::CommandBuffer, first_attachment: u32, color_blend_equations: &[vk::ColorBlendEquationEXT])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetColorBlendEquationEXT.html>
- `fn cmd_set_color_write_mask(self: &Self, command_buffer: vk::CommandBuffer, first_attachment: u32, color_write_masks: &[vk::ColorComponentFlags])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetColorWriteMaskEXT.html>
- `fn cmd_set_rasterization_stream(self: &Self, command_buffer: vk::CommandBuffer, rasterization_stream: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetRasterizationStreamEXT.html>
- `fn cmd_set_conservative_rasterization_mode(self: &Self, command_buffer: vk::CommandBuffer, conservative_rasterization_mode: vk::ConservativeRasterizationModeEXT)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetConservativeRasterizationModeEXT.html>
- `fn cmd_set_extra_primitive_overestimation_size(self: &Self, command_buffer: vk::CommandBuffer, extra_primitive_overestimation_size: f32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetExtraPrimitiveOverestimationSizeEXT.html>
- `fn cmd_set_depth_clip_enable(self: &Self, command_buffer: vk::CommandBuffer, depth_clip_enable: bool)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetDepthClipEnableEXT.html>
- `fn cmd_set_sample_locations_enable(self: &Self, command_buffer: vk::CommandBuffer, sample_locations_enable: bool)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetSampleLocationsEnableEXT.html>
- `fn cmd_set_color_blend_advanced(self: &Self, command_buffer: vk::CommandBuffer, first_attachment: u32, color_blend_advanced: &[vk::ColorBlendAdvancedEXT])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetColorBlendAdvancedEXT.html>
- `fn cmd_set_provoking_vertex_mode(self: &Self, command_buffer: vk::CommandBuffer, provoking_vertex_mode: vk::ProvokingVertexModeEXT)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetProvokingVertexModeEXT.html>
- `fn cmd_set_line_rasterization_mode(self: &Self, command_buffer: vk::CommandBuffer, line_rasterization_mode: vk::LineRasterizationModeEXT)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetLineRasterizationModeEXT.html>
- `fn cmd_set_line_stipple_enable(self: &Self, command_buffer: vk::CommandBuffer, stippled_line_enable: bool)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetLineStippleEnableEXT.html>
- `fn cmd_set_depth_clip_negative_one_to_one(self: &Self, command_buffer: vk::CommandBuffer, negative_one_to_one: bool)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetDepthClipNegativeOneToOneEXT.html>
- `fn cmd_set_viewport_w_scaling_enable_nv(self: &Self, command_buffer: vk::CommandBuffer, viewport_w_scaling_enable: bool)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetViewportWScalingEnableNV.html>
- `fn cmd_set_viewport_swizzle_nv(self: &Self, command_buffer: vk::CommandBuffer, first_attachment: u32, viewport_swizzles: &[vk::ViewportSwizzleNV])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetViewportSwizzleNV.html>
- `fn cmd_set_coverage_to_color_enable_nv(self: &Self, command_buffer: vk::CommandBuffer, coverage_to_color_enable: bool)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetCoverageToColorEnableNV.html>
- `fn cmd_set_coverage_to_color_location_nv(self: &Self, command_buffer: vk::CommandBuffer, coverage_to_color_location: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetCoverageToColorLocationNV.html>
- `fn cmd_set_coverage_modulation_mode_nv(self: &Self, command_buffer: vk::CommandBuffer, coverage_modulation_mode: vk::CoverageModulationModeNV)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetCoverageModulationModeNV.html>
- `fn cmd_set_coverage_modulation_table_enable_nv(self: &Self, command_buffer: vk::CommandBuffer, coverage_modulation_table_enable: bool)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetCoverageModulationTableEnableNV.html>
- `fn cmd_set_coverage_modulation_table_nv(self: &Self, command_buffer: vk::CommandBuffer, coverage_modulation_table: &[f32])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetCoverageModulationTableNV.html>
- `fn cmd_set_shading_rate_image_enable_nv(self: &Self, command_buffer: vk::CommandBuffer, shading_rate_image_enable: bool)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetShadingRateImageEnableNV.html>
- `fn cmd_set_representative_fragment_test_enable_nv(self: &Self, command_buffer: vk::CommandBuffer, representative_fragment_test_enable: bool)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetRepresentativeFragmentTestEnableNV.html>
- `fn cmd_set_coverage_reduction_mode_nv(self: &Self, command_buffer: vk::CommandBuffer, coverage_reduction_mode: vk::CoverageReductionModeNV)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetCoverageReductionModeNV.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::shader_object::DeviceFn

*Struct*

Raw VK_EXT_shader_object device-level function pointers

**Fields:**
- `create_shaders_ext: PFN_vkCreateShadersEXT`
- `destroy_shader_ext: PFN_vkDestroyShaderEXT`
- `get_shader_binary_data_ext: PFN_vkGetShaderBinaryDataEXT`
- `cmd_bind_shaders_ext: PFN_vkCmdBindShadersEXT`
- `cmd_set_cull_mode_ext: PFN_vkCmdSetCullMode`
- `cmd_set_front_face_ext: PFN_vkCmdSetFrontFace`
- `cmd_set_primitive_topology_ext: PFN_vkCmdSetPrimitiveTopology`
- `cmd_set_viewport_with_count_ext: PFN_vkCmdSetViewportWithCount`
- `cmd_set_scissor_with_count_ext: PFN_vkCmdSetScissorWithCount`
- `cmd_bind_vertex_buffers2_ext: PFN_vkCmdBindVertexBuffers2`
- `cmd_set_depth_test_enable_ext: PFN_vkCmdSetDepthTestEnable`
- `cmd_set_depth_write_enable_ext: PFN_vkCmdSetDepthWriteEnable`
- `cmd_set_depth_compare_op_ext: PFN_vkCmdSetDepthCompareOp`
- `cmd_set_depth_bounds_test_enable_ext: PFN_vkCmdSetDepthBoundsTestEnable`
- `cmd_set_stencil_test_enable_ext: PFN_vkCmdSetStencilTestEnable`
- `cmd_set_stencil_op_ext: PFN_vkCmdSetStencilOp`
- `cmd_set_vertex_input_ext: PFN_vkCmdSetVertexInputEXT`
- `cmd_set_patch_control_points_ext: PFN_vkCmdSetPatchControlPointsEXT`
- `cmd_set_rasterizer_discard_enable_ext: PFN_vkCmdSetRasterizerDiscardEnable`
- `cmd_set_depth_bias_enable_ext: PFN_vkCmdSetDepthBiasEnable`
- `cmd_set_logic_op_ext: PFN_vkCmdSetLogicOpEXT`
- `cmd_set_primitive_restart_enable_ext: PFN_vkCmdSetPrimitiveRestartEnable`
- `cmd_set_tessellation_domain_origin_ext: PFN_vkCmdSetTessellationDomainOriginEXT`
- `cmd_set_depth_clamp_enable_ext: PFN_vkCmdSetDepthClampEnableEXT`
- `cmd_set_polygon_mode_ext: PFN_vkCmdSetPolygonModeEXT`
- `cmd_set_rasterization_samples_ext: PFN_vkCmdSetRasterizationSamplesEXT`
- `cmd_set_sample_mask_ext: PFN_vkCmdSetSampleMaskEXT`
- `cmd_set_alpha_to_coverage_enable_ext: PFN_vkCmdSetAlphaToCoverageEnableEXT`
- `cmd_set_alpha_to_one_enable_ext: PFN_vkCmdSetAlphaToOneEnableEXT`
- `cmd_set_logic_op_enable_ext: PFN_vkCmdSetLogicOpEnableEXT`
- `cmd_set_color_blend_enable_ext: PFN_vkCmdSetColorBlendEnableEXT`
- `cmd_set_color_blend_equation_ext: PFN_vkCmdSetColorBlendEquationEXT`
- `cmd_set_color_write_mask_ext: PFN_vkCmdSetColorWriteMaskEXT`
- `cmd_set_rasterization_stream_ext: PFN_vkCmdSetRasterizationStreamEXT`
- `cmd_set_conservative_rasterization_mode_ext: PFN_vkCmdSetConservativeRasterizationModeEXT`
- `cmd_set_extra_primitive_overestimation_size_ext: PFN_vkCmdSetExtraPrimitiveOverestimationSizeEXT`
- `cmd_set_depth_clip_enable_ext: PFN_vkCmdSetDepthClipEnableEXT`
- `cmd_set_sample_locations_enable_ext: PFN_vkCmdSetSampleLocationsEnableEXT`
- `cmd_set_color_blend_advanced_ext: PFN_vkCmdSetColorBlendAdvancedEXT`
- `cmd_set_provoking_vertex_mode_ext: PFN_vkCmdSetProvokingVertexModeEXT`
- `cmd_set_line_rasterization_mode_ext: PFN_vkCmdSetLineRasterizationModeEXT`
- `cmd_set_line_stipple_enable_ext: PFN_vkCmdSetLineStippleEnableEXT`
- `cmd_set_depth_clip_negative_one_to_one_ext: PFN_vkCmdSetDepthClipNegativeOneToOneEXT`
- `cmd_set_viewport_w_scaling_enable_nv: PFN_vkCmdSetViewportWScalingEnableNV`
- `cmd_set_viewport_swizzle_nv: PFN_vkCmdSetViewportSwizzleNV`
- `cmd_set_coverage_to_color_enable_nv: PFN_vkCmdSetCoverageToColorEnableNV`
- `cmd_set_coverage_to_color_location_nv: PFN_vkCmdSetCoverageToColorLocationNV`
- `cmd_set_coverage_modulation_mode_nv: PFN_vkCmdSetCoverageModulationModeNV`
- `cmd_set_coverage_modulation_table_enable_nv: PFN_vkCmdSetCoverageModulationTableEnableNV`
- `cmd_set_coverage_modulation_table_nv: PFN_vkCmdSetCoverageModulationTableNV`
- `cmd_set_shading_rate_image_enable_nv: PFN_vkCmdSetShadingRateImageEnableNV`
- `cmd_set_representative_fragment_test_enable_nv: PFN_vkCmdSetRepresentativeFragmentTestEnableNV`
- `cmd_set_coverage_reduction_mode_nv: PFN_vkCmdSetCoverageReductionModeNV`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



