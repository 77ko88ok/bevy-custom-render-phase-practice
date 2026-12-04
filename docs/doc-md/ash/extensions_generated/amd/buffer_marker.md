**ash > extensions_generated > amd > buffer_marker**

# Module: extensions_generated::amd::buffer_marker

## Contents

**Structs**

- [`Device`](#device) - VK_AMD_buffer_marker device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_AMD_buffer_marker device-level function pointers

---

## ash::extensions_generated::amd::buffer_marker::Device

*Struct*

VK_AMD_buffer_marker device-level functions

**Methods:**

- `fn cmd_write_buffer_marker(self: &Self, command_buffer: vk::CommandBuffer, pipeline_stage: vk::PipelineStageFlags, dst_buffer: vk::Buffer, dst_offset: vk::DeviceSize, marker: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdWriteBufferMarkerAMD.html>
- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::amd::buffer_marker::DeviceFn

*Struct*

Raw VK_AMD_buffer_marker device-level function pointers

**Fields:**
- `cmd_write_buffer_marker_amd: PFN_vkCmdWriteBufferMarkerAMD`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



