**ash > extensions_generated > khr > dynamic_rendering**

# Module: extensions_generated::khr::dynamic_rendering

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_dynamic_rendering device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_dynamic_rendering device-level function pointers

---

## ash::extensions_generated::khr::dynamic_rendering::Device

*Struct*

VK_KHR_dynamic_rendering device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn cmd_begin_rendering(self: &Self, command_buffer: vk::CommandBuffer, rendering_info: &vk::RenderingInfoKHR)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdBeginRenderingKHR.html>
- `fn cmd_end_rendering(self: &Self, command_buffer: vk::CommandBuffer)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdEndRenderingKHR.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::dynamic_rendering::DeviceFn

*Struct*

Raw VK_KHR_dynamic_rendering device-level function pointers

**Fields:**
- `cmd_begin_rendering_khr: PFN_vkCmdBeginRendering`
- `cmd_end_rendering_khr: PFN_vkCmdEndRendering`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



