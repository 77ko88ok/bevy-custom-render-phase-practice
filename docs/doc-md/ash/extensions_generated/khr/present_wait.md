**ash > extensions_generated > khr > present_wait**

# Module: extensions_generated::khr::present_wait

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_present_wait device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_present_wait device-level function pointers

---

## ash::extensions_generated::khr::present_wait::Device

*Struct*

VK_KHR_present_wait device-level functions

**Methods:**

- `fn wait_for_present(self: &Self, swapchain: vk::SwapchainKHR, present_id: u64, timeout: u64) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkWaitForPresentKHR.html>
- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::present_wait::DeviceFn

*Struct*

Raw VK_KHR_present_wait device-level function pointers

**Fields:**
- `wait_for_present_khr: PFN_vkWaitForPresentKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



