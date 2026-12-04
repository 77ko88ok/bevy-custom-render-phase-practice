**ash > extensions_generated > ext > calibrated_timestamps**

# Module: extensions_generated::ext::calibrated_timestamps

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_calibrated_timestamps device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_calibrated_timestamps device-level function pointers
- [`Instance`](#instance) - VK_EXT_calibrated_timestamps instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_EXT_calibrated_timestamps instance-level function pointers

---

## ash::extensions_generated::ext::calibrated_timestamps::Device

*Struct*

VK_EXT_calibrated_timestamps device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn get_calibrated_timestamps(self: &Self, info: &[vk::CalibratedTimestampInfoEXT]) -> VkResult<(Vec<u64>, u64)>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetCalibratedTimestampsEXT.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::calibrated_timestamps::DeviceFn

*Struct*

Raw VK_EXT_calibrated_timestamps device-level function pointers

**Fields:**
- `get_calibrated_timestamps_ext: PFN_vkGetCalibratedTimestampsKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::calibrated_timestamps::Instance

*Struct*

VK_EXT_calibrated_timestamps instance-level functions

**Methods:**

- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`
- `fn get_physical_device_calibrateable_time_domains(self: &Self, physical_device: vk::PhysicalDevice) -> VkResult<Vec<vk::TimeDomainEXT>>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceCalibrateableTimeDomainsEXT.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::calibrated_timestamps::InstanceFn

*Struct*

Raw VK_EXT_calibrated_timestamps instance-level function pointers

**Fields:**
- `get_physical_device_calibrateable_time_domains_ext: PFN_vkGetPhysicalDeviceCalibrateableTimeDomainsKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



