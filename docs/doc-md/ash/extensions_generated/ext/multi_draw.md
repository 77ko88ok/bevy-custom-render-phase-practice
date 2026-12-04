**ash > extensions_generated > ext > multi_draw**

# Module: extensions_generated::ext::multi_draw

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_multi_draw device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_multi_draw device-level function pointers

---

## ash::extensions_generated::ext::multi_draw::Device

*Struct*

VK_EXT_multi_draw device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::multi_draw::DeviceFn

*Struct*

Raw VK_EXT_multi_draw device-level function pointers

**Fields:**
- `cmd_draw_multi_ext: PFN_vkCmdDrawMultiEXT`
- `cmd_draw_multi_indexed_ext: PFN_vkCmdDrawMultiIndexedEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



