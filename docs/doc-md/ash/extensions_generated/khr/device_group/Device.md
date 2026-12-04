**ash > extensions_generated > khr > device_group > Device**

# Module: extensions_generated::khr::device_group::Device

## Contents

**Functions**

- [`acquire_next_image2`](#acquire_next_image2) - On success, returns the next image's index and whether the swapchain is suboptimal for the surface.
- [`get_device_group_present_capabilities`](#get_device_group_present_capabilities) - Requires [`VK_KHR_surface`] to be enabled.
- [`get_device_group_surface_present_modes`](#get_device_group_surface_present_modes) - Requires [`VK_KHR_surface`] to be enabled.

---

## ash::extensions_generated::khr::device_group::Device::acquire_next_image2

*Function*

On success, returns the next image's index and whether the swapchain is suboptimal for the surface.

Requires [`VK_KHR_swapchain`] to be enabled.

Also available as [`khr::swapchain::Device::acquire_next_image2()`] since [Vulkan 1.1].

<https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkAcquireNextImage2KHR.html>

[Vulkan 1.1]: https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/VK_VERSION_1_1.html
[`VK_KHR_swapchain`]: https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/VK_KHR_swapchain.html

```rust
fn acquire_next_image2(self: &Self, acquire_info: &vk::AcquireNextImageInfoKHR) -> VkResult<(u32, bool)>
```



## ash::extensions_generated::khr::device_group::Device::get_device_group_present_capabilities

*Function*

Requires [`VK_KHR_surface`] to be enabled.

Also available as [`khr::swapchain::Device::get_device_group_present_capabilities()`] since [Vulkan 1.1].

<https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDeviceGroupPresentCapabilitiesKHR.html>

[Vulkan 1.1]: https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/VK_VERSION_1_1.html
[`VK_KHR_surface`]: https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/VK_KHR_surface.html

```rust
fn get_device_group_present_capabilities(self: &Self, device_group_present_capabilities: & mut vk::DeviceGroupPresentCapabilitiesKHR) -> VkResult<()>
```



## ash::extensions_generated::khr::device_group::Device::get_device_group_surface_present_modes

*Function*

Requires [`VK_KHR_surface`] to be enabled.

Also available as [`khr::swapchain::Device::get_device_group_surface_present_modes()`] since [Vulkan 1.1].

<https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDeviceGroupSurfacePresentModesKHR.html>

[Vulkan 1.1]: https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/VK_VERSION_1_1.html
[`VK_KHR_surface`]: https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/VK_KHR_surface.html

```rust
fn get_device_group_surface_present_modes(self: &Self, surface: vk::SurfaceKHR) -> VkResult<vk::DeviceGroupPresentModeFlagsKHR>
```



