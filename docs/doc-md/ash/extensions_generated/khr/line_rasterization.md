**ash > extensions_generated > khr > line_rasterization**

# Module: extensions_generated::khr::line_rasterization

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_line_rasterization device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_line_rasterization device-level function pointers

---

## ash::extensions_generated::khr::line_rasterization::Device

*Struct*

VK_KHR_line_rasterization device-level functions

**Methods:**

- `fn cmd_set_line_stipple(self: &Self, command_buffer: vk::CommandBuffer, line_stipple_factor: u32, line_stipple_pattern: u16)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetLineStippleKHR.html>
- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::line_rasterization::DeviceFn

*Struct*

Raw VK_KHR_line_rasterization device-level function pointers

**Fields:**
- `cmd_set_line_stipple_khr: PFN_vkCmdSetLineStippleKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



