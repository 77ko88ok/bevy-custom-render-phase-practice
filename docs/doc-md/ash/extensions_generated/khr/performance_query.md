**ash > extensions_generated > khr > performance_query**

# Module: extensions_generated::khr::performance_query

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_performance_query device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_performance_query device-level function pointers
- [`Instance`](#instance) - VK_KHR_performance_query instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_KHR_performance_query instance-level function pointers

---

## ash::extensions_generated::khr::performance_query::Device

*Struct*

VK_KHR_performance_query device-level functions

**Methods:**

- `fn acquire_profiling_lock(self: &Self, info: &vk::AcquireProfilingLockInfoKHR) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkAcquireProfilingLockKHR.html>
- `fn release_profiling_lock(self: &Self)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkReleaseProfilingLockKHR.html>
- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::performance_query::DeviceFn

*Struct*

Raw VK_KHR_performance_query device-level function pointers

**Fields:**
- `acquire_profiling_lock_khr: PFN_vkAcquireProfilingLockKHR`
- `release_profiling_lock_khr: PFN_vkReleaseProfilingLockKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::performance_query::Instance

*Struct*

VK_KHR_performance_query instance-level functions

**Methods:**

- `fn enumerate_physical_device_queue_family_performance_query_counters_len(self: &Self, physical_device: vk::PhysicalDevice, queue_family_index: u32) -> VkResult<usize>` - Retrieve the number of elements to pass to [`enumerate_physical_device_queue_family_performance_query_counters()`][Self::enumerate_physical_device_queue_family_performance_query_counters()]
- `fn enumerate_physical_device_queue_family_performance_query_counters(self: &Self, physical_device: vk::PhysicalDevice, queue_family_index: u32, out_counters: & mut [vk::PerformanceCounterKHR], out_counter_descriptions: & mut [vk::PerformanceCounterDescriptionKHR]) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkEnumeratePhysicalDeviceQueueFamilyPerformanceQueryCountersKHR.html>
- `fn get_physical_device_queue_family_performance_query_passes(self: &Self, physical_device: vk::PhysicalDevice, performance_query_create_info: &vk::QueryPoolPerformanceCreateInfoKHR) -> u32` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceQueueFamilyPerformanceQueryPassesKHR.html>
- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::performance_query::InstanceFn

*Struct*

Raw VK_KHR_performance_query instance-level function pointers

**Fields:**
- `enumerate_physical_device_queue_family_performance_query_counters_khr: PFN_vkEnumeratePhysicalDeviceQueueFamilyPerformanceQueryCountersKHR`
- `get_physical_device_queue_family_performance_query_passes_khr: PFN_vkGetPhysicalDeviceQueueFamilyPerformanceQueryPassesKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



