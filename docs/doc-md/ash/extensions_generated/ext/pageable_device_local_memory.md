**ash > extensions_generated > ext > pageable_device_local_memory**

# Module: extensions_generated::ext::pageable_device_local_memory

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_pageable_device_local_memory device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_pageable_device_local_memory device-level function pointers

---

## ash::extensions_generated::ext::pageable_device_local_memory::Device

*Struct*

VK_EXT_pageable_device_local_memory device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::pageable_device_local_memory::DeviceFn

*Struct*

Raw VK_EXT_pageable_device_local_memory device-level function pointers

**Fields:**
- `set_device_memory_priority_ext: PFN_vkSetDeviceMemoryPriorityEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



