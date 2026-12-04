**ash > extensions_generated > fuchsia > external_memory**

# Module: extensions_generated::fuchsia::external_memory

## Contents

**Structs**

- [`Device`](#device) - VK_FUCHSIA_external_memory device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_FUCHSIA_external_memory device-level function pointers

---

## ash::extensions_generated::fuchsia::external_memory::Device

*Struct*

VK_FUCHSIA_external_memory device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::fuchsia::external_memory::DeviceFn

*Struct*

Raw VK_FUCHSIA_external_memory device-level function pointers

**Fields:**
- `get_memory_zircon_handle_fuchsia: PFN_vkGetMemoryZirconHandleFUCHSIA`
- `get_memory_zircon_handle_properties_fuchsia: PFN_vkGetMemoryZirconHandlePropertiesFUCHSIA`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



