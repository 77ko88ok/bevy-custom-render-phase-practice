**ash > extensions_generated > android > external_memory_android_hardware_buffer**

# Module: extensions_generated::android::external_memory_android_hardware_buffer

## Contents

**Structs**

- [`Device`](#device) - VK_ANDROID_external_memory_android_hardware_buffer device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_ANDROID_external_memory_android_hardware_buffer device-level function pointers

---

## ash::extensions_generated::android::external_memory_android_hardware_buffer::Device

*Struct*

VK_ANDROID_external_memory_android_hardware_buffer device-level functions

**Methods:**

- `fn get_android_hardware_buffer_properties(self: &Self, buffer: *const vk::AHardwareBuffer, properties: & mut vk::AndroidHardwareBufferPropertiesANDROID) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetAndroidHardwareBufferPropertiesANDROID.html>
- `fn get_memory_android_hardware_buffer(self: &Self, info: &vk::MemoryGetAndroidHardwareBufferInfoANDROID) -> VkResult<*mut vk::AHardwareBuffer>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetMemoryAndroidHardwareBufferANDROID.html>
- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::android::external_memory_android_hardware_buffer::DeviceFn

*Struct*

Raw VK_ANDROID_external_memory_android_hardware_buffer device-level function pointers

**Fields:**
- `get_android_hardware_buffer_properties_android: PFN_vkGetAndroidHardwareBufferPropertiesANDROID`
- `get_memory_android_hardware_buffer_android: PFN_vkGetMemoryAndroidHardwareBufferANDROID`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



