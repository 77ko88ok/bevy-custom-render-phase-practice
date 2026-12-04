**ash > extensions_generated > nv > clip_space_w_scaling**

# Module: extensions_generated::nv::clip_space_w_scaling

## Contents

**Structs**

- [`Device`](#device) - VK_NV_clip_space_w_scaling device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_NV_clip_space_w_scaling device-level function pointers

---

## ash::extensions_generated::nv::clip_space_w_scaling::Device

*Struct*

VK_NV_clip_space_w_scaling device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::nv::clip_space_w_scaling::DeviceFn

*Struct*

Raw VK_NV_clip_space_w_scaling device-level function pointers

**Fields:**
- `cmd_set_viewport_w_scaling_nv: PFN_vkCmdSetViewportWScalingNV`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



