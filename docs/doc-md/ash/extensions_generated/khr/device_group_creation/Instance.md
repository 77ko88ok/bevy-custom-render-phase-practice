**ash > extensions_generated > khr > device_group_creation > Instance**

# Module: extensions_generated::khr::device_group_creation::Instance

## Contents

**Functions**

- [`enumerate_physical_device_groups`](#enumerate_physical_device_groups) - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkEnumeratePhysicalDeviceGroupsKHR.html>
- [`enumerate_physical_device_groups_len`](#enumerate_physical_device_groups_len) - Retrieve the number of elements to pass to [`enumerate_physical_device_groups()`][Self::enumerate_physical_device_groups()]

---

## ash::extensions_generated::khr::device_group_creation::Instance::enumerate_physical_device_groups

*Function*

<https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkEnumeratePhysicalDeviceGroupsKHR.html>

Call [`enumerate_physical_device_groups_len()`][Self::enumerate_physical_device_groups_len()] to query the number of elements to pass to `out`.
Be sure to [`Default::default()`]-initialize these elements and optionally set their `p_next` pointer.

```rust
fn enumerate_physical_device_groups(self: &Self, out: & mut [vk::PhysicalDeviceGroupProperties]) -> VkResult<()>
```



## ash::extensions_generated::khr::device_group_creation::Instance::enumerate_physical_device_groups_len

*Function*

Retrieve the number of elements to pass to [`enumerate_physical_device_groups()`][Self::enumerate_physical_device_groups()]

```rust
fn enumerate_physical_device_groups_len(self: &Self) -> VkResult<usize>
```



