**ash > extensions_generated > khr > get_surface_capabilities2 > Instance**

# Module: extensions_generated::khr::get_surface_capabilities2::Instance

## Contents

**Functions**

- [`get_physical_device_surface_formats2`](#get_physical_device_surface_formats2) - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceSurfaceFormats2KHR.html>
- [`get_physical_device_surface_formats2_len`](#get_physical_device_surface_formats2_len) - Retrieve the number of elements to pass to [`get_physical_device_surface_formats2()`][Self::get_physical_device_surface_formats2()]

---

## ash::extensions_generated::khr::get_surface_capabilities2::Instance::get_physical_device_surface_formats2

*Function*

<https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceSurfaceFormats2KHR.html>

Call [`get_physical_device_surface_formats2_len()`][Self::get_physical_device_surface_formats2_len()] to query the number of elements to pass to `out`.
Be sure to [`Default::default()`]-initialize these elements and optionally set their `p_next` pointer.

```rust
fn get_physical_device_surface_formats2(self: &Self, physical_device: vk::PhysicalDevice, surface_info: &vk::PhysicalDeviceSurfaceInfo2KHR, out: & mut [vk::SurfaceFormat2KHR]) -> VkResult<()>
```



## ash::extensions_generated::khr::get_surface_capabilities2::Instance::get_physical_device_surface_formats2_len

*Function*

Retrieve the number of elements to pass to [`get_physical_device_surface_formats2()`][Self::get_physical_device_surface_formats2()]

```rust
fn get_physical_device_surface_formats2_len(self: &Self, physical_device: vk::PhysicalDevice, surface_info: &vk::PhysicalDeviceSurfaceInfo2KHR) -> VkResult<usize>
```



