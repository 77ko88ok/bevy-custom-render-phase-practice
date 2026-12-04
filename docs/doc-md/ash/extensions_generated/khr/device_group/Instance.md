**ash > extensions_generated > khr > device_group > Instance**

# Module: extensions_generated::khr::device_group::Instance

## Contents

**Functions**

- [`get_physical_device_present_rectangles`](#get_physical_device_present_rectangles) - Requires [`VK_KHR_surface`] to be enabled.

---

## ash::extensions_generated::khr::device_group::Instance::get_physical_device_present_rectangles

*Function*

Requires [`VK_KHR_surface`] to be enabled.

Also available as [`khr::swapchain::Instance::get_physical_device_present_rectangles()`] since [Vulkan 1.1].

<https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDevicePresentRectanglesKHR.html>

[Vulkan 1.1]: https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/VK_VERSION_1_1.html
[`VK_KHR_surface`]: https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/VK_KHR_surface.html

```rust
fn get_physical_device_present_rectangles(self: &Self, physical_device: vk::PhysicalDevice, surface: vk::SurfaceKHR) -> VkResult<Vec<vk::Rect2D>>
```



