**ash > extensions_generated > khr > external_memory_win32**

# Module: extensions_generated::khr::external_memory_win32

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_external_memory_win32 device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_external_memory_win32 device-level function pointers

---

## ash::extensions_generated::khr::external_memory_win32::Device

*Struct*

VK_KHR_external_memory_win32 device-level functions

**Methods:**

- `fn get_memory_win32_handle(self: &Self, create_info: &vk::MemoryGetWin32HandleInfoKHR) -> VkResult<vk::HANDLE>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetMemoryWin32HandleKHR.html>
- `fn get_memory_win32_handle_properties(self: &Self, handle_type: vk::ExternalMemoryHandleTypeFlags, handle: vk::HANDLE, memory_win32_handle_properties: & mut vk::MemoryWin32HandlePropertiesKHR) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetMemoryWin32HandlePropertiesKHR.html>
- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::external_memory_win32::DeviceFn

*Struct*

Raw VK_KHR_external_memory_win32 device-level function pointers

**Fields:**
- `get_memory_win32_handle_khr: PFN_vkGetMemoryWin32HandleKHR`
- `get_memory_win32_handle_properties_khr: PFN_vkGetMemoryWin32HandlePropertiesKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



