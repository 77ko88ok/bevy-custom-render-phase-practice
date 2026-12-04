**ash > extensions_generated > huawei > cluster_culling_shader**

# Module: extensions_generated::huawei::cluster_culling_shader

## Contents

**Structs**

- [`Device`](#device) - VK_HUAWEI_cluster_culling_shader device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_HUAWEI_cluster_culling_shader device-level function pointers

---

## ash::extensions_generated::huawei::cluster_culling_shader::Device

*Struct*

VK_HUAWEI_cluster_culling_shader device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::huawei::cluster_culling_shader::DeviceFn

*Struct*

Raw VK_HUAWEI_cluster_culling_shader device-level function pointers

**Fields:**
- `cmd_draw_cluster_huawei: PFN_vkCmdDrawClusterHUAWEI`
- `cmd_draw_cluster_indirect_huawei: PFN_vkCmdDrawClusterIndirectHUAWEI`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



