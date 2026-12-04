**ash > extensions_generated > khr > maintenance4 > Device**

# Module: extensions_generated::khr::maintenance4::Device

## Contents

**Functions**

- [`get_device_image_sparse_memory_requirements`](#get_device_image_sparse_memory_requirements) - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDeviceImageSparseMemoryRequirementsKHR.html>
- [`get_device_image_sparse_memory_requirements_len`](#get_device_image_sparse_memory_requirements_len) - Retrieve the number of elements to pass to [`get_device_image_sparse_memory_requirements()`][Self::get_device_image_sparse_memory_requirements()]

---

## ash::extensions_generated::khr::maintenance4::Device::get_device_image_sparse_memory_requirements

*Function*

<https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDeviceImageSparseMemoryRequirementsKHR.html>

Call [`get_device_image_sparse_memory_requirements_len()`][Self::get_device_image_sparse_memory_requirements_len()] to query the number of elements to pass to `out`.
Be sure to [`Default::default()`]-initialize these elements and optionally set their `p_next` pointer.

```rust
fn get_device_image_sparse_memory_requirements(self: &Self, memory_requirements: &vk::DeviceImageMemoryRequirementsKHR, out: & mut [vk::SparseImageMemoryRequirements2])
```



## ash::extensions_generated::khr::maintenance4::Device::get_device_image_sparse_memory_requirements_len

*Function*

Retrieve the number of elements to pass to [`get_device_image_sparse_memory_requirements()`][Self::get_device_image_sparse_memory_requirements()]

```rust
fn get_device_image_sparse_memory_requirements_len(self: &Self, memory_requirements: &vk::DeviceImageMemoryRequirementsKHR) -> usize
```



