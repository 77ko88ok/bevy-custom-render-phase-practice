**ash > extensions_generated > khr > external_memory_fd**

# Module: extensions_generated::khr::external_memory_fd

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_external_memory_fd device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_external_memory_fd device-level function pointers

---

## ash::extensions_generated::khr::external_memory_fd::Device

*Struct*

VK_KHR_external_memory_fd device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn get_memory_fd(self: &Self, get_fd_info: &vk::MemoryGetFdInfoKHR) -> VkResult<i32>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetMemoryFdKHR.html>
- `fn get_memory_fd_properties(self: &Self, handle_type: vk::ExternalMemoryHandleTypeFlags, fd: i32, memory_fd_properties: & mut vk::MemoryFdPropertiesKHR) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetMemoryFdPropertiesKHR.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::external_memory_fd::DeviceFn

*Struct*

Raw VK_KHR_external_memory_fd device-level function pointers

**Fields:**
- `get_memory_fd_khr: PFN_vkGetMemoryFdKHR`
- `get_memory_fd_properties_khr: PFN_vkGetMemoryFdPropertiesKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



