**ash > extensions_generated > nv > shading_rate_image**

# Module: extensions_generated::nv::shading_rate_image

## Contents

**Structs**

- [`Device`](#device) - VK_NV_shading_rate_image device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_NV_shading_rate_image device-level function pointers

---

## ash::extensions_generated::nv::shading_rate_image::Device

*Struct*

VK_NV_shading_rate_image device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::nv::shading_rate_image::DeviceFn

*Struct*

Raw VK_NV_shading_rate_image device-level function pointers

**Fields:**
- `cmd_bind_shading_rate_image_nv: PFN_vkCmdBindShadingRateImageNV`
- `cmd_set_viewport_shading_rate_palette_nv: PFN_vkCmdSetViewportShadingRatePaletteNV`
- `cmd_set_coarse_sample_order_nv: PFN_vkCmdSetCoarseSampleOrderNV`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



