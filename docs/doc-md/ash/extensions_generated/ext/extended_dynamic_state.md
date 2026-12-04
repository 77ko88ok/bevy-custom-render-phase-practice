**ash > extensions_generated > ext > extended_dynamic_state**

# Module: extensions_generated::ext::extended_dynamic_state

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_extended_dynamic_state device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_extended_dynamic_state device-level function pointers

---

## ash::extensions_generated::ext::extended_dynamic_state::Device

*Struct*

VK_EXT_extended_dynamic_state device-level functions

**Methods:**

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
- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::extended_dynamic_state::DeviceFn

*Struct*

Raw VK_EXT_extended_dynamic_state device-level function pointers

**Fields:**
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

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



