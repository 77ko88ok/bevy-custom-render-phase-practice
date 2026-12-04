**ash > extensions_generated > ext > debug_marker**

# Module: extensions_generated::ext::debug_marker

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_debug_marker device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_debug_marker device-level function pointers

---

## ash::extensions_generated::ext::debug_marker::Device

*Struct*

VK_EXT_debug_marker device-level functions

**Methods:**

- `fn debug_marker_set_object_name(self: &Self, name_info: &vk::DebugMarkerObjectNameInfoEXT) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDebugMarkerSetObjectNameEXT.html>
- `fn cmd_debug_marker_begin(self: &Self, command_buffer: vk::CommandBuffer, marker_info: &vk::DebugMarkerMarkerInfoEXT)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdDebugMarkerBeginEXT.html>
- `fn cmd_debug_marker_end(self: &Self, command_buffer: vk::CommandBuffer)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdDebugMarkerEndEXT.html>
- `fn cmd_debug_marker_insert(self: &Self, command_buffer: vk::CommandBuffer, marker_info: &vk::DebugMarkerMarkerInfoEXT)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdDebugMarkerInsertEXT.html>
- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::debug_marker::DeviceFn

*Struct*

Raw VK_EXT_debug_marker device-level function pointers

**Fields:**
- `debug_marker_set_object_tag_ext: PFN_vkDebugMarkerSetObjectTagEXT`
- `debug_marker_set_object_name_ext: PFN_vkDebugMarkerSetObjectNameEXT`
- `cmd_debug_marker_begin_ext: PFN_vkCmdDebugMarkerBeginEXT`
- `cmd_debug_marker_end_ext: PFN_vkCmdDebugMarkerEndEXT`
- `cmd_debug_marker_insert_ext: PFN_vkCmdDebugMarkerInsertEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



