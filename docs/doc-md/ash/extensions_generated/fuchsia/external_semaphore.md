**ash > extensions_generated > fuchsia > external_semaphore**

# Module: extensions_generated::fuchsia::external_semaphore

## Contents

**Structs**

- [`Device`](#device) - VK_FUCHSIA_external_semaphore device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_FUCHSIA_external_semaphore device-level function pointers

---

## ash::extensions_generated::fuchsia::external_semaphore::Device

*Struct*

VK_FUCHSIA_external_semaphore device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::fuchsia::external_semaphore::DeviceFn

*Struct*

Raw VK_FUCHSIA_external_semaphore device-level function pointers

**Fields:**
- `import_semaphore_zircon_handle_fuchsia: PFN_vkImportSemaphoreZirconHandleFUCHSIA`
- `get_semaphore_zircon_handle_fuchsia: PFN_vkGetSemaphoreZirconHandleFUCHSIA`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



