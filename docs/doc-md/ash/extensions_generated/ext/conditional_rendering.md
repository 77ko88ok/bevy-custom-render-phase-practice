**ash > extensions_generated > ext > conditional_rendering**

# Module: extensions_generated::ext::conditional_rendering

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_conditional_rendering device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_conditional_rendering device-level function pointers

---

## ash::extensions_generated::ext::conditional_rendering::Device

*Struct*

VK_EXT_conditional_rendering device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::conditional_rendering::DeviceFn

*Struct*

Raw VK_EXT_conditional_rendering device-level function pointers

**Fields:**
- `cmd_begin_conditional_rendering_ext: PFN_vkCmdBeginConditionalRenderingEXT`
- `cmd_end_conditional_rendering_ext: PFN_vkCmdEndConditionalRenderingEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



