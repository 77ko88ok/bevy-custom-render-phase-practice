**ash > extensions_generated > google > display_timing**

# Module: extensions_generated::google::display_timing

## Contents

**Structs**

- [`Device`](#device) - VK_GOOGLE_display_timing device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_GOOGLE_display_timing device-level function pointers

---

## ash::extensions_generated::google::display_timing::Device

*Struct*

VK_GOOGLE_display_timing device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn get_past_presentation_timing(self: &Self, swapchain: vk::SwapchainKHR) -> VkResult<Vec<vk::PastPresentationTimingGOOGLE>>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPastPresentationTimingGOOGLE.html>
- `fn get_refresh_cycle_duration(self: &Self, swapchain: vk::SwapchainKHR) -> VkResult<vk::RefreshCycleDurationGOOGLE>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetRefreshCycleDurationGOOGLE.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::google::display_timing::DeviceFn

*Struct*

Raw VK_GOOGLE_display_timing device-level function pointers

**Fields:**
- `get_refresh_cycle_duration_google: PFN_vkGetRefreshCycleDurationGOOGLE`
- `get_past_presentation_timing_google: PFN_vkGetPastPresentationTimingGOOGLE`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



