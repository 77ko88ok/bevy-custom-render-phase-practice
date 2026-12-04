**ash > extensions_generated > ext > host_image_copy**

# Module: extensions_generated::ext::host_image_copy

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_host_image_copy device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_host_image_copy device-level function pointers

---

## ash::extensions_generated::ext::host_image_copy::Device

*Struct*

VK_EXT_host_image_copy device-level functions

**Methods:**

- `fn copy_memory_to_image(self: &Self, copy_memory_to_image_info: &vk::CopyMemoryToImageInfoEXT) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCopyMemoryToImageEXT.html>
- `fn copy_image_to_memory(self: &Self, copy_image_to_memory_info: &vk::CopyImageToMemoryInfoEXT) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCopyImageToMemoryEXT.html>
- `fn copy_image_to_image(self: &Self, copy_image_to_image_info: &vk::CopyImageToImageInfoEXT) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCopyImageToImageEXT.html>
- `fn transition_image_layout(self: &Self, transitions: &[vk::HostImageLayoutTransitionInfoEXT]) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkTransitionImageLayoutEXT.html>
- `fn get_image_subresource_layout2(self: &Self, image: vk::Image, subresource: &vk::ImageSubresource2EXT, layout: & mut vk::SubresourceLayout2EXT)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetImageSubresourceLayout2EXT.html>
- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::host_image_copy::DeviceFn

*Struct*

Raw VK_EXT_host_image_copy device-level function pointers

**Fields:**
- `copy_memory_to_image_ext: PFN_vkCopyMemoryToImageEXT`
- `copy_image_to_memory_ext: PFN_vkCopyImageToMemoryEXT`
- `copy_image_to_image_ext: PFN_vkCopyImageToImageEXT`
- `transition_image_layout_ext: PFN_vkTransitionImageLayoutEXT`
- `get_image_subresource_layout2_ext: PFN_vkGetImageSubresourceLayout2KHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



