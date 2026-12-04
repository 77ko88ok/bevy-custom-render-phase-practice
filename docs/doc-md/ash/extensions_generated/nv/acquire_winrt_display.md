**ash > extensions_generated > nv > acquire_winrt_display**

# Module: extensions_generated::nv::acquire_winrt_display

## Contents

**Structs**

- [`Instance`](#instance) - VK_NV_acquire_winrt_display instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_NV_acquire_winrt_display instance-level function pointers

---

## ash::extensions_generated::nv::acquire_winrt_display::Instance

*Struct*

VK_NV_acquire_winrt_display instance-level functions

**Methods:**

- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::nv::acquire_winrt_display::InstanceFn

*Struct*

Raw VK_NV_acquire_winrt_display instance-level function pointers

**Fields:**
- `acquire_winrt_display_nv: PFN_vkAcquireWinrtDisplayNV`
- `get_winrt_display_nv: PFN_vkGetWinrtDisplayNV`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



