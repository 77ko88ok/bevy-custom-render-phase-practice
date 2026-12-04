**ash > extensions_generated > ext > external_memory_host**

# Module: extensions_generated::ext::external_memory_host

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_external_memory_host device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_external_memory_host device-level function pointers

---

## ash::extensions_generated::ext::external_memory_host::Device

*Struct*

VK_EXT_external_memory_host device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::external_memory_host::DeviceFn

*Struct*

Raw VK_EXT_external_memory_host device-level function pointers

**Fields:**
- `get_memory_host_pointer_properties_ext: PFN_vkGetMemoryHostPointerPropertiesEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



