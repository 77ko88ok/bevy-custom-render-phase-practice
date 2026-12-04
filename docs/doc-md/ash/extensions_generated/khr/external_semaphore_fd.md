**ash > extensions_generated > khr > external_semaphore_fd**

# Module: extensions_generated::khr::external_semaphore_fd

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_external_semaphore_fd device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_external_semaphore_fd device-level function pointers

---

## ash::extensions_generated::khr::external_semaphore_fd::Device

*Struct*

VK_KHR_external_semaphore_fd device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn import_semaphore_fd(self: &Self, import_info: &vk::ImportSemaphoreFdInfoKHR) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkImportSemaphoreFdKHR.html>
- `fn get_semaphore_fd(self: &Self, get_info: &vk::SemaphoreGetFdInfoKHR) -> VkResult<i32>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetSemaphoreFdKHR.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::external_semaphore_fd::DeviceFn

*Struct*

Raw VK_KHR_external_semaphore_fd device-level function pointers

**Fields:**
- `import_semaphore_fd_khr: PFN_vkImportSemaphoreFdKHR`
- `get_semaphore_fd_khr: PFN_vkGetSemaphoreFdKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



