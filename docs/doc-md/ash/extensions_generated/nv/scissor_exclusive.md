**ash > extensions_generated > nv > scissor_exclusive**

# Module: extensions_generated::nv::scissor_exclusive

## Contents

**Structs**

- [`Device`](#device) - VK_NV_scissor_exclusive device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_NV_scissor_exclusive device-level function pointers

---

## ash::extensions_generated::nv::scissor_exclusive::Device

*Struct*

VK_NV_scissor_exclusive device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::nv::scissor_exclusive::DeviceFn

*Struct*

Raw VK_NV_scissor_exclusive device-level function pointers

**Fields:**
- `cmd_set_exclusive_scissor_enable_nv: PFN_vkCmdSetExclusiveScissorEnableNV`
- `cmd_set_exclusive_scissor_nv: PFN_vkCmdSetExclusiveScissorNV`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



