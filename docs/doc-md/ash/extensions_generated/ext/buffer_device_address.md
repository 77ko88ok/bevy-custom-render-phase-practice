**ash > extensions_generated > ext > buffer_device_address**

# Module: extensions_generated::ext::buffer_device_address

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_buffer_device_address device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_buffer_device_address device-level function pointers

---

## ash::extensions_generated::ext::buffer_device_address::Device

*Struct*

VK_EXT_buffer_device_address device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn get_buffer_device_address(self: &Self, info: &vk::BufferDeviceAddressInfoEXT) -> vk::DeviceAddress` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetBufferDeviceAddressEXT.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::buffer_device_address::DeviceFn

*Struct*

Raw VK_EXT_buffer_device_address device-level function pointers

**Fields:**
- `get_buffer_device_address_ext: PFN_vkGetBufferDeviceAddress`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



