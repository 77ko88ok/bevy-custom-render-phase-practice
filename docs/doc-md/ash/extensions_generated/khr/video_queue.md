**ash > extensions_generated > khr > video_queue**

# Module: extensions_generated::khr::video_queue

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_video_queue device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_video_queue device-level function pointers
- [`Instance`](#instance) - VK_KHR_video_queue instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_KHR_video_queue instance-level function pointers

---

## ash::extensions_generated::khr::video_queue::Device

*Struct*

VK_KHR_video_queue device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::video_queue::DeviceFn

*Struct*

Raw VK_KHR_video_queue device-level function pointers

**Fields:**
- `create_video_session_khr: PFN_vkCreateVideoSessionKHR`
- `destroy_video_session_khr: PFN_vkDestroyVideoSessionKHR`
- `get_video_session_memory_requirements_khr: PFN_vkGetVideoSessionMemoryRequirementsKHR`
- `bind_video_session_memory_khr: PFN_vkBindVideoSessionMemoryKHR`
- `create_video_session_parameters_khr: PFN_vkCreateVideoSessionParametersKHR`
- `update_video_session_parameters_khr: PFN_vkUpdateVideoSessionParametersKHR`
- `destroy_video_session_parameters_khr: PFN_vkDestroyVideoSessionParametersKHR`
- `cmd_begin_video_coding_khr: PFN_vkCmdBeginVideoCodingKHR`
- `cmd_end_video_coding_khr: PFN_vkCmdEndVideoCodingKHR`
- `cmd_control_video_coding_khr: PFN_vkCmdControlVideoCodingKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::video_queue::Instance

*Struct*

VK_KHR_video_queue instance-level functions

**Methods:**

- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::video_queue::InstanceFn

*Struct*

Raw VK_KHR_video_queue instance-level function pointers

**Fields:**
- `get_physical_device_video_capabilities_khr: PFN_vkGetPhysicalDeviceVideoCapabilitiesKHR`
- `get_physical_device_video_format_properties_khr: PFN_vkGetPhysicalDeviceVideoFormatPropertiesKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



