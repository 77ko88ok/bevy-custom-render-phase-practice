**ash > extensions_generated > ext > line_rasterization**

# Module: extensions_generated::ext::line_rasterization

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_line_rasterization device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_line_rasterization device-level function pointers

---

## ash::extensions_generated::ext::line_rasterization::Device

*Struct*

VK_EXT_line_rasterization device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::line_rasterization::DeviceFn

*Struct*

Raw VK_EXT_line_rasterization device-level function pointers

**Fields:**
- `cmd_set_line_stipple_ext: PFN_vkCmdSetLineStippleKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



