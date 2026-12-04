**ash > extensions_generated > ext > swapchain_maintenance1**

# Module: extensions_generated::ext::swapchain_maintenance1

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_swapchain_maintenance1 device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_swapchain_maintenance1 device-level function pointers

---

## ash::extensions_generated::ext::swapchain_maintenance1::Device

*Struct*

VK_EXT_swapchain_maintenance1 device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn release_swapchain_images(self: &Self, release_info: &vk::ReleaseSwapchainImagesInfoEXT) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkReleaseSwapchainImagesEXT.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::swapchain_maintenance1::DeviceFn

*Struct*

Raw VK_EXT_swapchain_maintenance1 device-level function pointers

**Fields:**
- `release_swapchain_images_ext: PFN_vkReleaseSwapchainImagesEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



