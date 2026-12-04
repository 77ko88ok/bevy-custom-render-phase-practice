**ash > extensions_generated > khr > device_group_creation**

# Module: extensions_generated::khr::device_group_creation

## Contents

**Structs**

- [`Instance`](#instance) - VK_KHR_device_group_creation instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_KHR_device_group_creation instance-level function pointers

---

## ash::extensions_generated::khr::device_group_creation::Instance

*Struct*

VK_KHR_device_group_creation instance-level functions

**Methods:**

- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`
- `fn enumerate_physical_device_groups_len(self: &Self) -> VkResult<usize>` - Retrieve the number of elements to pass to [`enumerate_physical_device_groups()`][Self::enumerate_physical_device_groups()]
- `fn enumerate_physical_device_groups(self: &Self, out: & mut [vk::PhysicalDeviceGroupProperties]) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkEnumeratePhysicalDeviceGroupsKHR.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::device_group_creation::InstanceFn

*Struct*

Raw VK_KHR_device_group_creation instance-level function pointers

**Fields:**
- `enumerate_physical_device_groups_khr: PFN_vkEnumeratePhysicalDeviceGroups`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



