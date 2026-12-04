**ash > instance > Instance**

# Module: instance::Instance

## Contents

**Functions**

- [`destroy_instance`](#destroy_instance) - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyInstance.html>
- [`enumerate_physical_device_groups`](#enumerate_physical_device_groups) - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkEnumeratePhysicalDeviceGroups.html>
- [`enumerate_physical_device_groups_len`](#enumerate_physical_device_groups_len) - Retrieve the number of elements to pass to [`enumerate_physical_device_groups()`][Self::enumerate_physical_device_groups()]
- [`get_physical_device_queue_family_properties2`](#get_physical_device_queue_family_properties2) - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceQueueFamilyProperties2.html>
- [`get_physical_device_queue_family_properties2_len`](#get_physical_device_queue_family_properties2_len) - Retrieve the number of elements to pass to [`get_physical_device_queue_family_properties2()`][Self::get_physical_device_queue_family_properties2()]
- [`get_physical_device_sparse_image_format_properties2`](#get_physical_device_sparse_image_format_properties2) - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceSparseImageFormatProperties2.html>
- [`get_physical_device_sparse_image_format_properties2_len`](#get_physical_device_sparse_image_format_properties2_len) - Retrieve the number of elements to pass to [`get_physical_device_sparse_image_format_properties2()`][Self::get_physical_device_sparse_image_format_properties2()]
- [`get_physical_device_tool_properties`](#get_physical_device_tool_properties) - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceToolProperties.html>
- [`get_physical_device_tool_properties_len`](#get_physical_device_tool_properties_len) - Retrieve the number of elements to pass to [`get_physical_device_tool_properties()`][Self::get_physical_device_tool_properties()]

---

## ash::instance::Instance::destroy_instance

*Function*

<https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyInstance.html>

```rust
fn destroy_instance(self: &Self, allocation_callbacks: Option<&vk::AllocationCallbacks>)
```



## ash::instance::Instance::enumerate_physical_device_groups

*Function*

<https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkEnumeratePhysicalDeviceGroups.html>

Call [`enumerate_physical_device_groups_len()`][Self::enumerate_physical_device_groups_len()] to query the number of elements to pass to `out`.
Be sure to [`Default::default()`]-initialize these elements and optionally set their `p_next` pointer.

```rust
fn enumerate_physical_device_groups(self: &Self, out: & mut [vk::PhysicalDeviceGroupProperties]) -> VkResult<()>
```



## ash::instance::Instance::enumerate_physical_device_groups_len

*Function*

Retrieve the number of elements to pass to [`enumerate_physical_device_groups()`][Self::enumerate_physical_device_groups()]

```rust
fn enumerate_physical_device_groups_len(self: &Self) -> VkResult<usize>
```



## ash::instance::Instance::get_physical_device_queue_family_properties2

*Function*

<https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceQueueFamilyProperties2.html>

Call [`get_physical_device_queue_family_properties2_len()`][Self::get_physical_device_queue_family_properties2_len()] to query the number of elements to pass to `out`.
Be sure to [`Default::default()`]-initialize these elements and optionally set their `p_next` pointer.

```rust
fn get_physical_device_queue_family_properties2(self: &Self, physical_device: vk::PhysicalDevice, out: & mut [vk::QueueFamilyProperties2])
```



## ash::instance::Instance::get_physical_device_queue_family_properties2_len

*Function*

Retrieve the number of elements to pass to [`get_physical_device_queue_family_properties2()`][Self::get_physical_device_queue_family_properties2()]

```rust
fn get_physical_device_queue_family_properties2_len(self: &Self, physical_device: vk::PhysicalDevice) -> usize
```



## ash::instance::Instance::get_physical_device_sparse_image_format_properties2

*Function*

<https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceSparseImageFormatProperties2.html>

Call [`get_physical_device_sparse_image_format_properties2_len()`][Self::get_physical_device_sparse_image_format_properties2_len()] to query the number of elements to pass to `out`.
Be sure to [`Default::default()`]-initialize these elements and optionally set their `p_next` pointer.

```rust
fn get_physical_device_sparse_image_format_properties2(self: &Self, physical_device: vk::PhysicalDevice, format_info: &vk::PhysicalDeviceSparseImageFormatInfo2, out: & mut [vk::SparseImageFormatProperties2])
```



## ash::instance::Instance::get_physical_device_sparse_image_format_properties2_len

*Function*

Retrieve the number of elements to pass to [`get_physical_device_sparse_image_format_properties2()`][Self::get_physical_device_sparse_image_format_properties2()]

```rust
fn get_physical_device_sparse_image_format_properties2_len(self: &Self, physical_device: vk::PhysicalDevice, format_info: &vk::PhysicalDeviceSparseImageFormatInfo2) -> usize
```



## ash::instance::Instance::get_physical_device_tool_properties

*Function*

<https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceToolProperties.html>

Call [`get_physical_device_tool_properties_len()`][Self::get_physical_device_tool_properties_len()] to query the number of elements to pass to `out`.
Be sure to [`Default::default()`]-initialize these elements and optionally set their `p_next` pointer.

```rust
fn get_physical_device_tool_properties(self: &Self, physical_device: vk::PhysicalDevice, out: & mut [vk::PhysicalDeviceToolProperties]) -> VkResult<()>
```



## ash::instance::Instance::get_physical_device_tool_properties_len

*Function*

Retrieve the number of elements to pass to [`get_physical_device_tool_properties()`][Self::get_physical_device_tool_properties()]

```rust
fn get_physical_device_tool_properties_len(self: &Self, physical_device: vk::PhysicalDevice) -> VkResult<usize>
```



