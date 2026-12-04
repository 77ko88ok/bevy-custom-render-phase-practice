**ash > extensions_generated > khr > buffer_device_address**

# Module: extensions_generated::khr::buffer_device_address

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_buffer_device_address device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_buffer_device_address device-level function pointers

---

## ash::extensions_generated::khr::buffer_device_address::Device

*Struct*

VK_KHR_buffer_device_address device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn get_buffer_device_address(self: &Self, info: &vk::BufferDeviceAddressInfoKHR) -> vk::DeviceAddress` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetBufferDeviceAddressKHR.html>
- `fn get_buffer_opaque_capture_address(self: &Self, info: &vk::BufferDeviceAddressInfoKHR) -> u64` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetBufferOpaqueCaptureAddressKHR.html>
- `fn get_device_memory_opaque_capture_address(self: &Self, info: &vk::DeviceMemoryOpaqueCaptureAddressInfoKHR) -> u64` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDeviceMemoryOpaqueCaptureAddressKHR.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::buffer_device_address::DeviceFn

*Struct*

Raw VK_KHR_buffer_device_address device-level function pointers

**Fields:**
- `get_buffer_device_address_khr: PFN_vkGetBufferDeviceAddress`
- `get_buffer_opaque_capture_address_khr: PFN_vkGetBufferOpaqueCaptureAddress`
- `get_device_memory_opaque_capture_address_khr: PFN_vkGetDeviceMemoryOpaqueCaptureAddress`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



