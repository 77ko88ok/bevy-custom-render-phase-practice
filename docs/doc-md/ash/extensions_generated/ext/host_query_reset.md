**ash > extensions_generated > ext > host_query_reset**

# Module: extensions_generated::ext::host_query_reset

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_host_query_reset device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_host_query_reset device-level function pointers

---

## ash::extensions_generated::ext::host_query_reset::Device

*Struct*

VK_EXT_host_query_reset device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::host_query_reset::DeviceFn

*Struct*

Raw VK_EXT_host_query_reset device-level function pointers

**Fields:**
- `reset_query_pool_ext: PFN_vkResetQueryPool`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



