**ash > extensions_generated > khr > maintenance5**

# Module: extensions_generated::khr::maintenance5

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_maintenance5 device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_maintenance5 device-level function pointers

---

## ash::extensions_generated::khr::maintenance5::Device

*Struct*

VK_KHR_maintenance5 device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn cmd_bind_index_buffer2(self: &Self, command_buffer: vk::CommandBuffer, buffer: vk::Buffer, offset: vk::DeviceSize, size: vk::DeviceSize, index_type: vk::IndexType)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdBindIndexBuffer2KHR.html>
- `fn get_rendering_area_granularity(self: &Self, rendering_area_info: &vk::RenderingAreaInfoKHR) -> vk::Extent2D` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetRenderingAreaGranularityKHR.html>
- `fn get_device_image_subresource_layout(self: &Self, info: &vk::DeviceImageSubresourceInfoKHR, layout: & mut vk::SubresourceLayout2KHR)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDeviceImageSubresourceLayoutKHR.html>
- `fn get_image_subresource_layout2(self: &Self, image: vk::Image, subresource: &vk::ImageSubresource2KHR, layout: & mut vk::SubresourceLayout2KHR)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetImageSubresourceLayout2KHR.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::maintenance5::DeviceFn

*Struct*

Raw VK_KHR_maintenance5 device-level function pointers

**Fields:**
- `cmd_bind_index_buffer2_khr: PFN_vkCmdBindIndexBuffer2KHR`
- `get_rendering_area_granularity_khr: PFN_vkGetRenderingAreaGranularityKHR`
- `get_device_image_subresource_layout_khr: PFN_vkGetDeviceImageSubresourceLayoutKHR`
- `get_image_subresource_layout2_khr: PFN_vkGetImageSubresourceLayout2KHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



