**ash > extensions_generated > fuchsia > imagepipe_surface**

# Module: extensions_generated::fuchsia::imagepipe_surface

## Contents

**Structs**

- [`Instance`](#instance) - VK_FUCHSIA_imagepipe_surface instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_FUCHSIA_imagepipe_surface instance-level function pointers

---

## ash::extensions_generated::fuchsia::imagepipe_surface::Instance

*Struct*

VK_FUCHSIA_imagepipe_surface instance-level functions

**Methods:**

- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::fuchsia::imagepipe_surface::InstanceFn

*Struct*

Raw VK_FUCHSIA_imagepipe_surface instance-level function pointers

**Fields:**
- `create_image_pipe_surface_fuchsia: PFN_vkCreateImagePipeSurfaceFUCHSIA`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



