**ash > extensions_generated > ext > discard_rectangles**

# Module: extensions_generated::ext::discard_rectangles

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_discard_rectangles device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_discard_rectangles device-level function pointers

---

## ash::extensions_generated::ext::discard_rectangles::Device

*Struct*

VK_EXT_discard_rectangles device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::discard_rectangles::DeviceFn

*Struct*

Raw VK_EXT_discard_rectangles device-level function pointers

**Fields:**
- `cmd_set_discard_rectangle_ext: PFN_vkCmdSetDiscardRectangleEXT`
- `cmd_set_discard_rectangle_enable_ext: PFN_vkCmdSetDiscardRectangleEnableEXT`
- `cmd_set_discard_rectangle_mode_ext: PFN_vkCmdSetDiscardRectangleModeEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



