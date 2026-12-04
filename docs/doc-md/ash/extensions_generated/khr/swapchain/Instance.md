**ash > extensions_generated > khr > swapchain > Instance**

# Module: extensions_generated::khr::swapchain::Instance

## Contents

**Functions**

- [`get_physical_device_present_rectangles`](#get_physical_device_present_rectangles) - Only available since [Vulkan 1.1].

---

## ash::extensions_generated::khr::swapchain::Instance::get_physical_device_present_rectangles

*Function*

Only available since [Vulkan 1.1].

Also available as [`khr::device_group::Instance::get_physical_device_present_rectangles()`]
when [`VK_KHR_surface`] is enabled.

<https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDevicePresentRectanglesKHR.html>

[Vulkan 1.1]: https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/VK_VERSION_1_1.html
[`VK_KHR_surface`]: https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/VK_KHR_surface.html

```rust
fn get_physical_device_present_rectangles(self: &Self, physical_device: vk::PhysicalDevice, surface: vk::SurfaceKHR) -> VkResult<Vec<vk::Rect2D>>
```



