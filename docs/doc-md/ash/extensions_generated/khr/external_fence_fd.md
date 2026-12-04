**ash > extensions_generated > khr > external_fence_fd**

# Module: extensions_generated::khr::external_fence_fd

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_external_fence_fd device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_external_fence_fd device-level function pointers

---

## ash::extensions_generated::khr::external_fence_fd::Device

*Struct*

VK_KHR_external_fence_fd device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn import_fence_fd(self: &Self, import_info: &vk::ImportFenceFdInfoKHR) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkImportFenceFdKHR.html>
- `fn get_fence_fd(self: &Self, get_info: &vk::FenceGetFdInfoKHR) -> VkResult<i32>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetFenceFdKHR.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::external_fence_fd::DeviceFn

*Struct*

Raw VK_KHR_external_fence_fd device-level function pointers

**Fields:**
- `import_fence_fd_khr: PFN_vkImportFenceFdKHR`
- `get_fence_fd_khr: PFN_vkGetFenceFdKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



