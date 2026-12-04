**ash > extensions_generated > ggp > stream_descriptor_surface**

# Module: extensions_generated::ggp::stream_descriptor_surface

## Contents

**Structs**

- [`Instance`](#instance) - VK_GGP_stream_descriptor_surface instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_GGP_stream_descriptor_surface instance-level function pointers

---

## ash::extensions_generated::ggp::stream_descriptor_surface::Instance

*Struct*

VK_GGP_stream_descriptor_surface instance-level functions

**Methods:**

- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ggp::stream_descriptor_surface::InstanceFn

*Struct*

Raw VK_GGP_stream_descriptor_surface instance-level function pointers

**Fields:**
- `create_stream_descriptor_surface_ggp: PFN_vkCreateStreamDescriptorSurfaceGGP`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



