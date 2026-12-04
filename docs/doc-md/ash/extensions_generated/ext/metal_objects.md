**ash > extensions_generated > ext > metal_objects**

# Module: extensions_generated::ext::metal_objects

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_metal_objects device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_metal_objects device-level function pointers

---

## ash::extensions_generated::ext::metal_objects::Device

*Struct*

VK_EXT_metal_objects device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::metal_objects::DeviceFn

*Struct*

Raw VK_EXT_metal_objects device-level function pointers

**Fields:**
- `export_metal_objects_ext: PFN_vkExportMetalObjectsEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



