**ash > extensions_generated > qcom > tile_properties**

# Module: extensions_generated::qcom::tile_properties

## Contents

**Structs**

- [`Device`](#device) - VK_QCOM_tile_properties device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_QCOM_tile_properties device-level function pointers

---

## ash::extensions_generated::qcom::tile_properties::Device

*Struct*

VK_QCOM_tile_properties device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::qcom::tile_properties::DeviceFn

*Struct*

Raw VK_QCOM_tile_properties device-level function pointers

**Fields:**
- `get_framebuffer_tile_properties_qcom: PFN_vkGetFramebufferTilePropertiesQCOM`
- `get_dynamic_rendering_tile_properties_qcom: PFN_vkGetDynamicRenderingTilePropertiesQCOM`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



