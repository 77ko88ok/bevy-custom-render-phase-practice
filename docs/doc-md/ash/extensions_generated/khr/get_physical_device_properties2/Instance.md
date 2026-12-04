**ash > extensions_generated > khr > get_physical_device_properties2 > Instance**

# Module: extensions_generated::khr::get_physical_device_properties2::Instance

## Contents

**Functions**

- [`get_physical_device_queue_family_properties2`](#get_physical_device_queue_family_properties2) - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceQueueFamilyProperties2KHR.html>
- [`get_physical_device_queue_family_properties2_len`](#get_physical_device_queue_family_properties2_len) - Retrieve the number of elements to pass to [`get_physical_device_queue_family_properties2()`][Self::get_physical_device_queue_family_properties2()]
- [`get_physical_device_sparse_image_format_properties2`](#get_physical_device_sparse_image_format_properties2) - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceSparseImageFormatProperties2KHR.html>
- [`get_physical_device_sparse_image_format_properties2_len`](#get_physical_device_sparse_image_format_properties2_len) - Retrieve the number of elements to pass to [`get_physical_device_sparse_image_format_properties2()`][Self::get_physical_device_sparse_image_format_properties2()]

---

## ash::extensions_generated::khr::get_physical_device_properties2::Instance::get_physical_device_queue_family_properties2

*Function*

<https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceQueueFamilyProperties2KHR.html>

Call [`get_physical_device_queue_family_properties2_len()`][Self::get_physical_device_queue_family_properties2_len()] to query the number of elements to pass to `out`.
Be sure to [`Default::default()`]-initialize these elements and optionally set their `p_next` pointer.

```rust
fn get_physical_device_queue_family_properties2(self: &Self, physical_device: vk::PhysicalDevice, out: & mut [vk::QueueFamilyProperties2KHR])
```



## ash::extensions_generated::khr::get_physical_device_properties2::Instance::get_physical_device_queue_family_properties2_len

*Function*

Retrieve the number of elements to pass to [`get_physical_device_queue_family_properties2()`][Self::get_physical_device_queue_family_properties2()]

```rust
fn get_physical_device_queue_family_properties2_len(self: &Self, physical_device: vk::PhysicalDevice) -> usize
```



## ash::extensions_generated::khr::get_physical_device_properties2::Instance::get_physical_device_sparse_image_format_properties2

*Function*

<https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceSparseImageFormatProperties2KHR.html>

Call [`get_physical_device_sparse_image_format_properties2_len()`][Self::get_physical_device_sparse_image_format_properties2_len()] to query the number of elements to pass to `out`.
Be sure to [`Default::default()`]-initialize these elements and optionally set their `p_next` pointer.

```rust
fn get_physical_device_sparse_image_format_properties2(self: &Self, physical_device: vk::PhysicalDevice, format_info: &vk::PhysicalDeviceSparseImageFormatInfo2KHR, out: & mut [vk::SparseImageFormatProperties2KHR])
```



## ash::extensions_generated::khr::get_physical_device_properties2::Instance::get_physical_device_sparse_image_format_properties2_len

*Function*

Retrieve the number of elements to pass to [`get_physical_device_sparse_image_format_properties2()`][Self::get_physical_device_sparse_image_format_properties2()]

```rust
fn get_physical_device_sparse_image_format_properties2_len(self: &Self, physical_device: vk::PhysicalDevice, format_info: &vk::PhysicalDeviceSparseImageFormatInfo2KHR) -> usize
```



