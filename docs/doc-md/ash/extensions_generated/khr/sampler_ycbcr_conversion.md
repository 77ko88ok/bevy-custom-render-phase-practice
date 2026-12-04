**ash > extensions_generated > khr > sampler_ycbcr_conversion**

# Module: extensions_generated::khr::sampler_ycbcr_conversion

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_sampler_ycbcr_conversion device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_sampler_ycbcr_conversion device-level function pointers

---

## ash::extensions_generated::khr::sampler_ycbcr_conversion::Device

*Struct*

VK_KHR_sampler_ycbcr_conversion device-level functions

**Methods:**

- `fn create_sampler_ycbcr_conversion(self: &Self, create_info: &vk::SamplerYcbcrConversionCreateInfo, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::SamplerYcbcrConversion>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateSamplerYcbcrConversion.html>
- `fn destroy_sampler_ycbcr_conversion(self: &Self, ycbcr_conversion: vk::SamplerYcbcrConversion, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroySamplerYcbcrConversion.html>
- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::sampler_ycbcr_conversion::DeviceFn

*Struct*

Raw VK_KHR_sampler_ycbcr_conversion device-level function pointers

**Fields:**
- `create_sampler_ycbcr_conversion_khr: PFN_vkCreateSamplerYcbcrConversion`
- `destroy_sampler_ycbcr_conversion_khr: PFN_vkDestroySamplerYcbcrConversion`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



