**ash > extensions_generated > ext > direct_mode_display**

# Module: extensions_generated::ext::direct_mode_display

## Contents

**Structs**

- [`Instance`](#instance) - VK_EXT_direct_mode_display instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_EXT_direct_mode_display instance-level function pointers

---

## ash::extensions_generated::ext::direct_mode_display::Instance

*Struct*

VK_EXT_direct_mode_display instance-level functions

**Methods:**

- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::direct_mode_display::InstanceFn

*Struct*

Raw VK_EXT_direct_mode_display instance-level function pointers

**Fields:**
- `release_display_ext: PFN_vkReleaseDisplayEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



