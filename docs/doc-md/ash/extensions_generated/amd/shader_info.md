**ash > extensions_generated > amd > shader_info**

# Module: extensions_generated::amd::shader_info

## Contents

**Structs**

- [`Device`](#device) - VK_AMD_shader_info device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_AMD_shader_info device-level function pointers

---

## ash::extensions_generated::amd::shader_info::Device

*Struct*

VK_AMD_shader_info device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn get_shader_info_statistics(self: &Self, pipeline: vk::Pipeline, shader_stage: vk::ShaderStageFlags) -> VkResult<vk::ShaderStatisticsInfoAMD>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetShaderInfoAMD.html> with [`vk::ShaderInfoTypeAMD::STATISTICS`]
- `fn get_shader_info_binary(self: &Self, pipeline: vk::Pipeline, shader_stage: vk::ShaderStageFlags) -> VkResult<Vec<u8>>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetShaderInfoAMD.html> with [`vk::ShaderInfoTypeAMD::BINARY`]
- `fn get_shader_info_disassembly(self: &Self, pipeline: vk::Pipeline, shader_stage: vk::ShaderStageFlags) -> VkResult<Vec<u8>>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetShaderInfoAMD.html> with [`vk::ShaderInfoTypeAMD::DISASSEMBLY`]

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::amd::shader_info::DeviceFn

*Struct*

Raw VK_AMD_shader_info device-level function pointers

**Fields:**
- `get_shader_info_amd: PFN_vkGetShaderInfoAMD`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



