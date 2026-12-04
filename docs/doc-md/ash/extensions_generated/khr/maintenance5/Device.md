**ash > extensions_generated > khr > maintenance5 > Device**

# Module: extensions_generated::khr::maintenance5::Device

## Contents

**Functions**

- [`get_image_subresource_layout2`](#get_image_subresource_layout2) - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetImageSubresourceLayout2KHR.html>

---

## ash::extensions_generated::khr::maintenance5::Device::get_image_subresource_layout2

*Function*

<https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetImageSubresourceLayout2KHR.html>

Also available as [`ext::host_image_copy::Device::get_image_subresource_layout2()`]
when [`VK_EXT_host_image_copy`] is enabled.

Also available as [`ext::image_compression_control::Device::get_image_subresource_layout2()`]
when [`VK_EXT_image_compression_control`] is enabled.

[`VK_EXT_host_image_copy`]: https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/VK_EXT_host_image_copy.html
[`VK_EXT_image_compression_control`]: https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/VK_EXT_image_compression_control.html

```rust
fn get_image_subresource_layout2(self: &Self, image: vk::Image, subresource: &vk::ImageSubresource2KHR, layout: & mut vk::SubresourceLayout2KHR)
```



