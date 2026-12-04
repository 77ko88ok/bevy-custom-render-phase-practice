**ash > extensions_generated > android > native_buffer**

# Module: extensions_generated::android::native_buffer

## Contents

**Structs**

- [`Device`](#device) - VK_ANDROID_native_buffer device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_ANDROID_native_buffer device-level function pointers

---

## ash::extensions_generated::android::native_buffer::Device

*Struct*

VK_ANDROID_native_buffer device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::android::native_buffer::DeviceFn

*Struct*

Raw VK_ANDROID_native_buffer device-level function pointers

**Fields:**
- `get_swapchain_gralloc_usage_android: PFN_vkGetSwapchainGrallocUsageANDROID`
- `acquire_image_android: PFN_vkAcquireImageANDROID`
- `queue_signal_release_image_android: PFN_vkQueueSignalReleaseImageANDROID`
- `get_swapchain_gralloc_usage2_android: PFN_vkGetSwapchainGrallocUsage2ANDROID`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



