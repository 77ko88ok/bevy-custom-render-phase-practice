**ash > device > Device**

# Module: device::Device

## Contents

**Functions**

- [`destroy_device`](#destroy_device) - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyDevice.html>
- [`get_device_image_sparse_memory_requirements`](#get_device_image_sparse_memory_requirements) - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDeviceImageSparseMemoryRequirements.html>
- [`get_device_image_sparse_memory_requirements_len`](#get_device_image_sparse_memory_requirements_len) - Retrieve the number of elements to pass to [`get_device_image_sparse_memory_requirements()`][Self::get_device_image_sparse_memory_requirements()]
- [`get_image_sparse_memory_requirements2`](#get_image_sparse_memory_requirements2) - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetImageSparseMemoryRequirements2.html>
- [`get_image_sparse_memory_requirements2_len`](#get_image_sparse_memory_requirements2_len) - Retrieve the number of elements to pass to [`get_image_sparse_memory_requirements2()`][Self::get_image_sparse_memory_requirements2()]

---

## ash::device::Device::destroy_device

*Function*

<https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyDevice.html>

```rust
fn destroy_device(self: &Self, allocation_callbacks: Option<&vk::AllocationCallbacks>)
```



## ash::device::Device::get_device_image_sparse_memory_requirements

*Function*

<https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDeviceImageSparseMemoryRequirements.html>

Call [`get_device_image_sparse_memory_requirements_len()`][Self::get_device_image_sparse_memory_requirements_len()] to query the number of elements to pass to `out`.
Be sure to [`Default::default()`]-initialize these elements and optionally set their `p_next` pointer.

```rust
fn get_device_image_sparse_memory_requirements(self: &Self, memory_requirements: &vk::DeviceImageMemoryRequirements, out: & mut [vk::SparseImageMemoryRequirements2])
```



## ash::device::Device::get_device_image_sparse_memory_requirements_len

*Function*

Retrieve the number of elements to pass to [`get_device_image_sparse_memory_requirements()`][Self::get_device_image_sparse_memory_requirements()]

```rust
fn get_device_image_sparse_memory_requirements_len(self: &Self, memory_requirements: &vk::DeviceImageMemoryRequirements) -> usize
```



## ash::device::Device::get_image_sparse_memory_requirements2

*Function*

<https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetImageSparseMemoryRequirements2.html>

Call [`get_image_sparse_memory_requirements2_len()`][Self::get_image_sparse_memory_requirements2_len()] to query the number of elements to pass to `out`.
Be sure to [`Default::default()`]-initialize these elements and optionally set their `p_next` pointer.

```rust
fn get_image_sparse_memory_requirements2(self: &Self, info: &vk::ImageSparseMemoryRequirementsInfo2, out: & mut [vk::SparseImageMemoryRequirements2])
```



## ash::device::Device::get_image_sparse_memory_requirements2_len

*Function*

Retrieve the number of elements to pass to [`get_image_sparse_memory_requirements2()`][Self::get_image_sparse_memory_requirements2()]

```rust
fn get_image_sparse_memory_requirements2_len(self: &Self, info: &vk::ImageSparseMemoryRequirementsInfo2) -> usize
```



