**ash > extensions_generated > nv > fragment_shading_rate_enums**

# Module: extensions_generated::nv::fragment_shading_rate_enums

## Contents

**Structs**

- [`Device`](#device) - VK_NV_fragment_shading_rate_enums device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_NV_fragment_shading_rate_enums device-level function pointers

---

## ash::extensions_generated::nv::fragment_shading_rate_enums::Device

*Struct*

VK_NV_fragment_shading_rate_enums device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::nv::fragment_shading_rate_enums::DeviceFn

*Struct*

Raw VK_NV_fragment_shading_rate_enums device-level function pointers

**Fields:**
- `cmd_set_fragment_shading_rate_enum_nv: PFN_vkCmdSetFragmentShadingRateEnumNV`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



