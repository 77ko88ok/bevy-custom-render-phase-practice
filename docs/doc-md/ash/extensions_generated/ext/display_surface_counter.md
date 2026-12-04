**ash > extensions_generated > ext > display_surface_counter**

# Module: extensions_generated::ext::display_surface_counter

## Contents

**Structs**

- [`Instance`](#instance) - VK_EXT_display_surface_counter instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_EXT_display_surface_counter instance-level function pointers

---

## ash::extensions_generated::ext::display_surface_counter::Instance

*Struct*

VK_EXT_display_surface_counter instance-level functions

**Methods:**

- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::display_surface_counter::InstanceFn

*Struct*

Raw VK_EXT_display_surface_counter instance-level function pointers

**Fields:**
- `get_physical_device_surface_capabilities2_ext: PFN_vkGetPhysicalDeviceSurfaceCapabilities2EXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



