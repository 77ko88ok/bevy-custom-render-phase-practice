**ash > extensions_generated > khr > maintenance3**

# Module: extensions_generated::khr::maintenance3

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_maintenance3 device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_maintenance3 device-level function pointers

---

## ash::extensions_generated::khr::maintenance3::Device

*Struct*

VK_KHR_maintenance3 device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn get_descriptor_set_layout_support(self: &Self, create_info: &vk::DescriptorSetLayoutCreateInfo, out: & mut vk::DescriptorSetLayoutSupportKHR)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDescriptorSetLayoutSupportKHR.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::maintenance3::DeviceFn

*Struct*

Raw VK_KHR_maintenance3 device-level function pointers

**Fields:**
- `get_descriptor_set_layout_support_khr: PFN_vkGetDescriptorSetLayoutSupport`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



