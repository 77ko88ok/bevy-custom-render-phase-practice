**ash > extensions_generated > huawei > invocation_mask**

# Module: extensions_generated::huawei::invocation_mask

## Contents

**Structs**

- [`Device`](#device) - VK_HUAWEI_invocation_mask device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_HUAWEI_invocation_mask device-level function pointers

---

## ash::extensions_generated::huawei::invocation_mask::Device

*Struct*

VK_HUAWEI_invocation_mask device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::huawei::invocation_mask::DeviceFn

*Struct*

Raw VK_HUAWEI_invocation_mask device-level function pointers

**Fields:**
- `cmd_bind_invocation_mask_huawei: PFN_vkCmdBindInvocationMaskHUAWEI`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



