**ash > extensions_generated > ext > acquire_xlib_display**

# Module: extensions_generated::ext::acquire_xlib_display

## Contents

**Structs**

- [`Instance`](#instance) - VK_EXT_acquire_xlib_display instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_EXT_acquire_xlib_display instance-level function pointers

---

## ash::extensions_generated::ext::acquire_xlib_display::Instance

*Struct*

VK_EXT_acquire_xlib_display instance-level functions

**Methods:**

- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::acquire_xlib_display::InstanceFn

*Struct*

Raw VK_EXT_acquire_xlib_display instance-level function pointers

**Fields:**
- `acquire_xlib_display_ext: PFN_vkAcquireXlibDisplayEXT`
- `get_rand_r_output_display_ext: PFN_vkGetRandROutputDisplayEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



