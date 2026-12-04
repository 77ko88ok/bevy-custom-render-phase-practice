**ash > extensions_generated > khr > cooperative_matrix**

# Module: extensions_generated::khr::cooperative_matrix

## Contents

**Structs**

- [`Instance`](#instance) - VK_KHR_cooperative_matrix instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_KHR_cooperative_matrix instance-level function pointers

---

## ash::extensions_generated::khr::cooperative_matrix::Instance

*Struct*

VK_KHR_cooperative_matrix instance-level functions

**Methods:**

- `fn get_physical_device_cooperative_matrix_properties(self: &Self, physical_device: vk::PhysicalDevice) -> VkResult<Vec<vk::CooperativeMatrixPropertiesKHR>>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceCooperativeMatrixPropertiesKHR.html>
- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::cooperative_matrix::InstanceFn

*Struct*

Raw VK_KHR_cooperative_matrix instance-level function pointers

**Fields:**
- `get_physical_device_cooperative_matrix_properties_khr: PFN_vkGetPhysicalDeviceCooperativeMatrixPropertiesKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



