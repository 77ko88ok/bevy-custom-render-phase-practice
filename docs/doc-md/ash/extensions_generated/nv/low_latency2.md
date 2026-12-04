**ash > extensions_generated > nv > low_latency2**

# Module: extensions_generated::nv::low_latency2

## Contents

**Structs**

- [`Device`](#device) - VK_NV_low_latency2 device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_NV_low_latency2 device-level function pointers

---

## ash::extensions_generated::nv::low_latency2::Device

*Struct*

VK_NV_low_latency2 device-level functions

**Methods:**

- `fn set_latency_sleep_mode(self: &Self, swapchain: vk::SwapchainKHR, sleep_mode_info: Option<&vk::LatencySleepModeInfoNV>) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkSetLatencySleepModeNV.html>
- `fn latency_sleep(self: &Self, swapchain: vk::SwapchainKHR, sleep_info: &vk::LatencySleepInfoNV) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkLatencySleepNV.html>
- `fn set_latency_marker(self: &Self, swapchain: vk::SwapchainKHR, latency_marker_info: &vk::SetLatencyMarkerInfoNV)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkSetLatencyMarkerNV.html>
- `fn get_latency_timings(self: &Self, swapchain: vk::SwapchainKHR, latency_marker_info: & mut vk::GetLatencyMarkerInfoNV)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetLatencyTimingsNV.html>
- `fn queue_notify_out_of_band(self: &Self, queue: vk::Queue, queue_type_info: &vk::OutOfBandQueueTypeInfoNV)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkQueueNotifyOutOfBandNV.html>
- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::nv::low_latency2::DeviceFn

*Struct*

Raw VK_NV_low_latency2 device-level function pointers

**Fields:**
- `set_latency_sleep_mode_nv: PFN_vkSetLatencySleepModeNV`
- `latency_sleep_nv: PFN_vkLatencySleepNV`
- `set_latency_marker_nv: PFN_vkSetLatencyMarkerNV`
- `get_latency_timings_nv: PFN_vkGetLatencyTimingsNV`
- `queue_notify_out_of_band_nv: PFN_vkQueueNotifyOutOfBandNV`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



