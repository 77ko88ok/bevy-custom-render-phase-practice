**ash > extensions_generated > qnx > screen_surface**

# Module: extensions_generated::qnx::screen_surface

## Contents

**Structs**

- [`Instance`](#instance) - VK_QNX_screen_surface instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_QNX_screen_surface instance-level function pointers

---

## ash::extensions_generated::qnx::screen_surface::Instance

*Struct*

VK_QNX_screen_surface instance-level functions

**Methods:**

- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::qnx::screen_surface::InstanceFn

*Struct*

Raw VK_QNX_screen_surface instance-level function pointers

**Fields:**
- `create_screen_surface_qnx: PFN_vkCreateScreenSurfaceQNX`
- `get_physical_device_screen_presentation_support_qnx: PFN_vkGetPhysicalDeviceScreenPresentationSupportQNX`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



