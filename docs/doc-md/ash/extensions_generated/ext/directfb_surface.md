**ash > extensions_generated > ext > directfb_surface**

# Module: extensions_generated::ext::directfb_surface

## Contents

**Structs**

- [`Instance`](#instance) - VK_EXT_directfb_surface instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_EXT_directfb_surface instance-level function pointers

---

## ash::extensions_generated::ext::directfb_surface::Instance

*Struct*

VK_EXT_directfb_surface instance-level functions

**Methods:**

- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::directfb_surface::InstanceFn

*Struct*

Raw VK_EXT_directfb_surface instance-level function pointers

**Fields:**
- `create_direct_fb_surface_ext: PFN_vkCreateDirectFBSurfaceEXT`
- `get_physical_device_direct_fb_presentation_support_ext: PFN_vkGetPhysicalDeviceDirectFBPresentationSupportEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



