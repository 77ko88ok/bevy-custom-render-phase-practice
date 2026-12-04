**ash > extensions_generated > khr > video_encode_queue**

# Module: extensions_generated::khr::video_encode_queue

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_video_encode_queue device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_video_encode_queue device-level function pointers
- [`Instance`](#instance) - VK_KHR_video_encode_queue instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_KHR_video_encode_queue instance-level function pointers

---

## ash::extensions_generated::khr::video_encode_queue::Device

*Struct*

VK_KHR_video_encode_queue device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::video_encode_queue::DeviceFn

*Struct*

Raw VK_KHR_video_encode_queue device-level function pointers

**Fields:**
- `get_encoded_video_session_parameters_khr: PFN_vkGetEncodedVideoSessionParametersKHR`
- `cmd_encode_video_khr: PFN_vkCmdEncodeVideoKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::video_encode_queue::Instance

*Struct*

VK_KHR_video_encode_queue instance-level functions

**Methods:**

- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::video_encode_queue::InstanceFn

*Struct*

Raw VK_KHR_video_encode_queue instance-level function pointers

**Fields:**
- `get_physical_device_video_encode_quality_level_properties_khr: PFN_vkGetPhysicalDeviceVideoEncodeQualityLevelPropertiesKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



