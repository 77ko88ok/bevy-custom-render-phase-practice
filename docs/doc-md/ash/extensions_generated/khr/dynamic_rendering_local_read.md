**ash > extensions_generated > khr > dynamic_rendering_local_read**

# Module: extensions_generated::khr::dynamic_rendering_local_read

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_dynamic_rendering_local_read device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_dynamic_rendering_local_read device-level function pointers

---

## ash::extensions_generated::khr::dynamic_rendering_local_read::Device

*Struct*

VK_KHR_dynamic_rendering_local_read device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn cmd_set_rendering_attachment_locations(self: &Self, command_buffer: vk::CommandBuffer, location_info: &vk::RenderingAttachmentLocationInfoKHR)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetRenderingAttachmentLocationsKHR.html>
- `fn cmd_set_rendering_input_attachment_indices(self: &Self, command_buffer: vk::CommandBuffer, location_info: &vk::RenderingInputAttachmentIndexInfoKHR)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetRenderingInputAttachmentIndicesKHR.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::dynamic_rendering_local_read::DeviceFn

*Struct*

Raw VK_KHR_dynamic_rendering_local_read device-level function pointers

**Fields:**
- `cmd_set_rendering_attachment_locations_khr: PFN_vkCmdSetRenderingAttachmentLocationsKHR`
- `cmd_set_rendering_input_attachment_indices_khr: PFN_vkCmdSetRenderingInputAttachmentIndicesKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



