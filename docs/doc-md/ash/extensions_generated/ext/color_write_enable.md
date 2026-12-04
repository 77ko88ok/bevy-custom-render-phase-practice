**ash > extensions_generated > ext > color_write_enable**

# Module: extensions_generated::ext::color_write_enable

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_color_write_enable device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_color_write_enable device-level function pointers

---

## ash::extensions_generated::ext::color_write_enable::Device

*Struct*

VK_EXT_color_write_enable device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::color_write_enable::DeviceFn

*Struct*

Raw VK_EXT_color_write_enable device-level function pointers

**Fields:**
- `cmd_set_color_write_enable_ext: PFN_vkCmdSetColorWriteEnableEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



