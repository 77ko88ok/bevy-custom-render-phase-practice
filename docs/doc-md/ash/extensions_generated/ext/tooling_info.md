**ash > extensions_generated > ext > tooling_info**

# Module: extensions_generated::ext::tooling_info

## Contents

**Structs**

- [`Instance`](#instance) - VK_EXT_tooling_info instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_EXT_tooling_info instance-level function pointers

---

## ash::extensions_generated::ext::tooling_info::Instance

*Struct*

VK_EXT_tooling_info instance-level functions

**Methods:**

- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`
- `fn get_physical_device_tool_properties(self: &Self, physical_device: vk::PhysicalDevice) -> VkResult<Vec<vk::PhysicalDeviceToolPropertiesEXT>>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceToolPropertiesEXT.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::tooling_info::InstanceFn

*Struct*

Raw VK_EXT_tooling_info instance-level function pointers

**Fields:**
- `get_physical_device_tool_properties_ext: PFN_vkGetPhysicalDeviceToolProperties`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



