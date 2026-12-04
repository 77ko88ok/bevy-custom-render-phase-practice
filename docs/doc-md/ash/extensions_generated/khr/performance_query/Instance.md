**ash > extensions_generated > khr > performance_query > Instance**

# Module: extensions_generated::khr::performance_query::Instance

## Contents

**Functions**

- [`enumerate_physical_device_queue_family_performance_query_counters`](#enumerate_physical_device_queue_family_performance_query_counters) - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkEnumeratePhysicalDeviceQueueFamilyPerformanceQueryCountersKHR.html>
- [`enumerate_physical_device_queue_family_performance_query_counters_len`](#enumerate_physical_device_queue_family_performance_query_counters_len) - Retrieve the number of elements to pass to [`enumerate_physical_device_queue_family_performance_query_counters()`][Self::enumerate_physical_device_queue_family_performance_query_counters()]

---

## ash::extensions_generated::khr::performance_query::Instance::enumerate_physical_device_queue_family_performance_query_counters

*Function*

<https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkEnumeratePhysicalDeviceQueueFamilyPerformanceQueryCountersKHR.html>

Call [`enumerate_physical_device_queue_family_performance_query_counters_len()`][Self::enumerate_physical_device_queue_family_performance_query_counters_len()] to query the number of elements to pass to `out_counters` and `out_counter_descriptions`.
Be sure to [`Default::default()`]-initialize these elements and optionally set their `p_next` pointer.

```rust
fn enumerate_physical_device_queue_family_performance_query_counters(self: &Self, physical_device: vk::PhysicalDevice, queue_family_index: u32, out_counters: & mut [vk::PerformanceCounterKHR], out_counter_descriptions: & mut [vk::PerformanceCounterDescriptionKHR]) -> VkResult<()>
```



## ash::extensions_generated::khr::performance_query::Instance::enumerate_physical_device_queue_family_performance_query_counters_len

*Function*

Retrieve the number of elements to pass to [`enumerate_physical_device_queue_family_performance_query_counters()`][Self::enumerate_physical_device_queue_family_performance_query_counters()]

```rust
fn enumerate_physical_device_queue_family_performance_query_counters_len(self: &Self, physical_device: vk::PhysicalDevice, queue_family_index: u32) -> VkResult<usize>
```



