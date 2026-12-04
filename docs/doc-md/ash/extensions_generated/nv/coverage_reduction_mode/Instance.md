**ash > extensions_generated > nv > coverage_reduction_mode > Instance**

# Module: extensions_generated::nv::coverage_reduction_mode::Instance

## Contents

**Functions**

- [`get_physical_device_supported_framebuffer_mixed_samples_combinations`](#get_physical_device_supported_framebuffer_mixed_samples_combinations) - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceSupportedFramebufferMixedSamplesCombinationsNV.html>
- [`get_physical_device_supported_framebuffer_mixed_samples_combinations_len`](#get_physical_device_supported_framebuffer_mixed_samples_combinations_len) - Retrieve the number of elements to pass to [`get_physical_device_supported_framebuffer_mixed_samples_combinations()`][Self::get_physical_device_supported_framebuffer_mixed_samples_combinations()]

---

## ash::extensions_generated::nv::coverage_reduction_mode::Instance::get_physical_device_supported_framebuffer_mixed_samples_combinations

*Function*

<https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceSupportedFramebufferMixedSamplesCombinationsNV.html>

Call [`get_physical_device_supported_framebuffer_mixed_samples_combinations_len()`][Self::get_physical_device_supported_framebuffer_mixed_samples_combinations_len()] to query the number of elements to pass to `out`.
Be sure to [`Default::default()`]-initialize these elements and optionally set their `p_next` pointer.

```rust
fn get_physical_device_supported_framebuffer_mixed_samples_combinations(self: &Self, physical_device: vk::PhysicalDevice, out: & mut [vk::FramebufferMixedSamplesCombinationNV]) -> VkResult<()>
```



## ash::extensions_generated::nv::coverage_reduction_mode::Instance::get_physical_device_supported_framebuffer_mixed_samples_combinations_len

*Function*

Retrieve the number of elements to pass to [`get_physical_device_supported_framebuffer_mixed_samples_combinations()`][Self::get_physical_device_supported_framebuffer_mixed_samples_combinations()]

```rust
fn get_physical_device_supported_framebuffer_mixed_samples_combinations_len(self: &Self, physical_device: vk::PhysicalDevice) -> VkResult<usize>
```



