**ash > extensions_generated > amd > draw_indirect_count**

# Module: extensions_generated::amd::draw_indirect_count

## Contents

**Structs**

- [`Device`](#device) - VK_AMD_draw_indirect_count device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_AMD_draw_indirect_count device-level function pointers

---

## ash::extensions_generated::amd::draw_indirect_count::Device

*Struct*

VK_AMD_draw_indirect_count device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::amd::draw_indirect_count::DeviceFn

*Struct*

Raw VK_AMD_draw_indirect_count device-level function pointers

**Fields:**
- `cmd_draw_indirect_count_amd: PFN_vkCmdDrawIndirectCount`
- `cmd_draw_indexed_indirect_count_amd: PFN_vkCmdDrawIndexedIndirectCount`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



