**ash > extensions_generated > khr > get_display_properties2**

# Module: extensions_generated::khr::get_display_properties2

## Contents

**Structs**

- [`Instance`](#instance) - VK_KHR_get_display_properties2 instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_KHR_get_display_properties2 instance-level function pointers

---

## ash::extensions_generated::khr::get_display_properties2::Instance

*Struct*

VK_KHR_get_display_properties2 instance-level functions

**Methods:**

- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::get_display_properties2::InstanceFn

*Struct*

Raw VK_KHR_get_display_properties2 instance-level function pointers

**Fields:**
- `get_physical_device_display_properties2_khr: PFN_vkGetPhysicalDeviceDisplayProperties2KHR`
- `get_physical_device_display_plane_properties2_khr: PFN_vkGetPhysicalDeviceDisplayPlaneProperties2KHR`
- `get_display_mode_properties2_khr: PFN_vkGetDisplayModeProperties2KHR`
- `get_display_plane_capabilities2_khr: PFN_vkGetDisplayPlaneCapabilities2KHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



