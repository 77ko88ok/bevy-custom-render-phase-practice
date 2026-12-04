**ash > extensions_generated > khr > external_semaphore_win32**

# Module: extensions_generated::khr::external_semaphore_win32

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_external_semaphore_win32 device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_external_semaphore_win32 device-level function pointers

---

## ash::extensions_generated::khr::external_semaphore_win32::Device

*Struct*

VK_KHR_external_semaphore_win32 device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn import_semaphore_win32_handle(self: &Self, import_info: &vk::ImportSemaphoreWin32HandleInfoKHR) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkImportSemaphoreWin32HandleKHR.html>
- `fn get_semaphore_win32_handle(self: &Self, get_info: &vk::SemaphoreGetWin32HandleInfoKHR) -> VkResult<vk::HANDLE>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetSemaphoreWin32HandleKHR.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::external_semaphore_win32::DeviceFn

*Struct*

Raw VK_KHR_external_semaphore_win32 device-level function pointers

**Fields:**
- `import_semaphore_win32_handle_khr: PFN_vkImportSemaphoreWin32HandleKHR`
- `get_semaphore_win32_handle_khr: PFN_vkGetSemaphoreWin32HandleKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



