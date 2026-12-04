**ash > extensions_generated > qnx > external_memory_screen_buffer**

# Module: extensions_generated::qnx::external_memory_screen_buffer

## Contents

**Structs**

- [`Device`](#device) - VK_QNX_external_memory_screen_buffer device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_QNX_external_memory_screen_buffer device-level function pointers

---

## ash::extensions_generated::qnx::external_memory_screen_buffer::Device

*Struct*

VK_QNX_external_memory_screen_buffer device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::qnx::external_memory_screen_buffer::DeviceFn

*Struct*

Raw VK_QNX_external_memory_screen_buffer device-level function pointers

**Fields:**
- `get_screen_buffer_properties_qnx: PFN_vkGetScreenBufferPropertiesQNX`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



