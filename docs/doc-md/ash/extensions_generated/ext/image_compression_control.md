**ash > extensions_generated > ext > image_compression_control**

# Module: extensions_generated::ext::image_compression_control

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_image_compression_control device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_image_compression_control device-level function pointers

---

## ash::extensions_generated::ext::image_compression_control::Device

*Struct*

VK_EXT_image_compression_control device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn get_image_subresource_layout2(self: &Self, image: vk::Image, subresource: &vk::ImageSubresource2EXT, layout: & mut vk::SubresourceLayout2EXT)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetImageSubresourceLayout2EXT.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::image_compression_control::DeviceFn

*Struct*

Raw VK_EXT_image_compression_control device-level function pointers

**Fields:**
- `get_image_subresource_layout2_ext: PFN_vkGetImageSubresourceLayout2KHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



