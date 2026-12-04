**ash > extensions_generated > ext > sample_locations**

# Module: extensions_generated::ext::sample_locations

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_sample_locations device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_sample_locations device-level function pointers
- [`Instance`](#instance) - VK_EXT_sample_locations instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_EXT_sample_locations instance-level function pointers

---

## ash::extensions_generated::ext::sample_locations::Device

*Struct*

VK_EXT_sample_locations device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn cmd_set_sample_locations(self: &Self, command_buffer: vk::CommandBuffer, sample_locations_info: &vk::SampleLocationsInfoEXT)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetSampleLocationsEXT.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::sample_locations::DeviceFn

*Struct*

Raw VK_EXT_sample_locations device-level function pointers

**Fields:**
- `cmd_set_sample_locations_ext: PFN_vkCmdSetSampleLocationsEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::sample_locations::Instance

*Struct*

VK_EXT_sample_locations instance-level functions

**Methods:**

- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`
- `fn get_physical_device_multisample_properties(self: &Self, physical_device: vk::PhysicalDevice, samples: vk::SampleCountFlags, multisample_properties: & mut vk::MultisamplePropertiesEXT)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceMultisamplePropertiesEXT.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::sample_locations::InstanceFn

*Struct*

Raw VK_EXT_sample_locations instance-level function pointers

**Fields:**
- `get_physical_device_multisample_properties_ext: PFN_vkGetPhysicalDeviceMultisamplePropertiesEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



