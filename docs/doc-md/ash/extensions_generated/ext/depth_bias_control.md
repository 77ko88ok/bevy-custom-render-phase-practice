**ash > extensions_generated > ext > depth_bias_control**

# Module: extensions_generated::ext::depth_bias_control

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_depth_bias_control device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_depth_bias_control device-level function pointers

---

## ash::extensions_generated::ext::depth_bias_control::Device

*Struct*

VK_EXT_depth_bias_control device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::depth_bias_control::DeviceFn

*Struct*

Raw VK_EXT_depth_bias_control device-level function pointers

**Fields:**
- `cmd_set_depth_bias2_ext: PFN_vkCmdSetDepthBias2EXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



