**ash > extensions_generated > khr > display_swapchain**

# Module: extensions_generated::khr::display_swapchain

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_display_swapchain device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_display_swapchain device-level function pointers

---

## ash::extensions_generated::khr::display_swapchain::Device

*Struct*

VK_KHR_display_swapchain device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn create_shared_swapchains(self: &Self, create_infos: &[vk::SwapchainCreateInfoKHR], allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<Vec<vk::SwapchainKHR>>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateSharedSwapchainsKHR.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::display_swapchain::DeviceFn

*Struct*

Raw VK_KHR_display_swapchain device-level function pointers

**Fields:**
- `create_shared_swapchains_khr: PFN_vkCreateSharedSwapchainsKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



