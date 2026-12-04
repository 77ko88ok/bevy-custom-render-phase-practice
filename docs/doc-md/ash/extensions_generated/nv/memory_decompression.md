**ash > extensions_generated > nv > memory_decompression**

# Module: extensions_generated::nv::memory_decompression

## Contents

**Structs**

- [`Device`](#device) - VK_NV_memory_decompression device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_NV_memory_decompression device-level function pointers

---

## ash::extensions_generated::nv::memory_decompression::Device

*Struct*

VK_NV_memory_decompression device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn cmd_decompress_memory(self: &Self, command_buffer: vk::CommandBuffer, decompress_memory_regions: &[vk::DecompressMemoryRegionNV])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdDecompressMemoryNV.html>
- `fn cmd_decompress_memory_indirect_count(self: &Self, command_buffer: vk::CommandBuffer, indirect_commands_address: vk::DeviceAddress, indirect_commands_count_address: vk::DeviceAddress, stride: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdDecompressMemoryIndirectCountNV.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::nv::memory_decompression::DeviceFn

*Struct*

Raw VK_NV_memory_decompression device-level function pointers

**Fields:**
- `cmd_decompress_memory_nv: PFN_vkCmdDecompressMemoryNV`
- `cmd_decompress_memory_indirect_count_nv: PFN_vkCmdDecompressMemoryIndirectCountNV`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



