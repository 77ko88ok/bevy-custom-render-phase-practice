**ash > extensions_generated > fuchsia > buffer_collection**

# Module: extensions_generated::fuchsia::buffer_collection

## Contents

**Structs**

- [`Device`](#device) - VK_FUCHSIA_buffer_collection device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_FUCHSIA_buffer_collection device-level function pointers

---

## ash::extensions_generated::fuchsia::buffer_collection::Device

*Struct*

VK_FUCHSIA_buffer_collection device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::fuchsia::buffer_collection::DeviceFn

*Struct*

Raw VK_FUCHSIA_buffer_collection device-level function pointers

**Fields:**
- `create_buffer_collection_fuchsia: PFN_vkCreateBufferCollectionFUCHSIA`
- `set_buffer_collection_image_constraints_fuchsia: PFN_vkSetBufferCollectionImageConstraintsFUCHSIA`
- `set_buffer_collection_buffer_constraints_fuchsia: PFN_vkSetBufferCollectionBufferConstraintsFUCHSIA`
- `destroy_buffer_collection_fuchsia: PFN_vkDestroyBufferCollectionFUCHSIA`
- `get_buffer_collection_properties_fuchsia: PFN_vkGetBufferCollectionPropertiesFUCHSIA`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



