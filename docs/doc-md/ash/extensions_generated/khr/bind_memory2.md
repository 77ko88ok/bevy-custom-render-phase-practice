**ash > extensions_generated > khr > bind_memory2**

# Module: extensions_generated::khr::bind_memory2

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_bind_memory2 device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_bind_memory2 device-level function pointers

---

## ash::extensions_generated::khr::bind_memory2::Device

*Struct*

VK_KHR_bind_memory2 device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::bind_memory2::DeviceFn

*Struct*

Raw VK_KHR_bind_memory2 device-level function pointers

**Fields:**
- `bind_buffer_memory2_khr: PFN_vkBindBufferMemory2`
- `bind_image_memory2_khr: PFN_vkBindImageMemory2`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



