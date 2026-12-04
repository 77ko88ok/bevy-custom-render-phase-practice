**ash > extensions_generated > nv > external_memory_win32**

# Module: extensions_generated::nv::external_memory_win32

## Contents

**Structs**

- [`Device`](#device) - VK_NV_external_memory_win32 device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_NV_external_memory_win32 device-level function pointers

---

## ash::extensions_generated::nv::external_memory_win32::Device

*Struct*

VK_NV_external_memory_win32 device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::nv::external_memory_win32::DeviceFn

*Struct*

Raw VK_NV_external_memory_win32 device-level function pointers

**Fields:**
- `get_memory_win32_handle_nv: PFN_vkGetMemoryWin32HandleNV`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



