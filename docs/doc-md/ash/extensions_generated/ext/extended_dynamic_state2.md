**ash > extensions_generated > ext > extended_dynamic_state2**

# Module: extensions_generated::ext::extended_dynamic_state2

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_extended_dynamic_state2 device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_extended_dynamic_state2 device-level function pointers

---

## ash::extensions_generated::ext::extended_dynamic_state2::Device

*Struct*

VK_EXT_extended_dynamic_state2 device-level functions

**Methods:**

- `fn cmd_set_patch_control_points(self: &Self, command_buffer: vk::CommandBuffer, patch_control_points: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetPatchControlPointsEXT.html>
- `fn cmd_set_rasterizer_discard_enable(self: &Self, command_buffer: vk::CommandBuffer, rasterizer_discard_enable: bool)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetRasterizerDiscardEnableEXT.html>
- `fn cmd_set_depth_bias_enable(self: &Self, command_buffer: vk::CommandBuffer, depth_bias_enable: bool)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetDepthBiasEnableEXT.html>
- `fn cmd_set_logic_op(self: &Self, command_buffer: vk::CommandBuffer, logic_op: vk::LogicOp)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetLogicOpEXT.html>
- `fn cmd_set_primitive_restart_enable(self: &Self, command_buffer: vk::CommandBuffer, primitive_restart_enable: bool)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetPrimitiveRestartEnableEXT.html>
- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::extended_dynamic_state2::DeviceFn

*Struct*

Raw VK_EXT_extended_dynamic_state2 device-level function pointers

**Fields:**
- `cmd_set_patch_control_points_ext: PFN_vkCmdSetPatchControlPointsEXT`
- `cmd_set_rasterizer_discard_enable_ext: PFN_vkCmdSetRasterizerDiscardEnable`
- `cmd_set_depth_bias_enable_ext: PFN_vkCmdSetDepthBiasEnable`
- `cmd_set_logic_op_ext: PFN_vkCmdSetLogicOpEXT`
- `cmd_set_primitive_restart_enable_ext: PFN_vkCmdSetPrimitiveRestartEnable`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



