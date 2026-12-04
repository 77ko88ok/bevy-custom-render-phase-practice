**ash > extensions_generated > ext > host_image_copy > Device**

# Module: extensions_generated::ext::host_image_copy::Device

## Contents

**Functions**

- [`get_image_subresource_layout2`](#get_image_subresource_layout2) - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetImageSubresourceLayout2EXT.html>

---

## ash::extensions_generated::ext::host_image_copy::Device::get_image_subresource_layout2

*Function*

<https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetImageSubresourceLayout2EXT.html>

Also available as [`khr::maintenance5::Device::get_image_subresource_layout2()`]
when [`VK_KHR_maintenance5`] is enabled.

Also available as [`ext::image_compression_control::Device::get_image_subresource_layout2()`]
when [`VK_EXT_image_compression_control`] is enabled.

[`VK_KHR_maintenance5`]: https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/VK_KHR_maintenance5.html
[`VK_EXT_image_compression_control`]: https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/VK_EXT_image_compression_control.html

```rust
fn get_image_subresource_layout2(self: &Self, image: vk::Image, subresource: &vk::ImageSubresource2EXT, layout: & mut vk::SubresourceLayout2EXT)
```



