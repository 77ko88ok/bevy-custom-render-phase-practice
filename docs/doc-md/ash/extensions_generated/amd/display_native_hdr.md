**ash > extensions_generated > amd > display_native_hdr**

# Module: extensions_generated::amd::display_native_hdr

## Contents

**Structs**

- [`Device`](#device) - VK_AMD_display_native_hdr device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_AMD_display_native_hdr device-level function pointers

---

## ash::extensions_generated::amd::display_native_hdr::Device

*Struct*

VK_AMD_display_native_hdr device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::amd::display_native_hdr::DeviceFn

*Struct*

Raw VK_AMD_display_native_hdr device-level function pointers

**Fields:**
- `set_local_dimming_amd: PFN_vkSetLocalDimmingAMD`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



