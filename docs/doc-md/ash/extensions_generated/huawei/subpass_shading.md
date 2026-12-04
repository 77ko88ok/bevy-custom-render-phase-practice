**ash > extensions_generated > huawei > subpass_shading**

# Module: extensions_generated::huawei::subpass_shading

## Contents

**Structs**

- [`Device`](#device) - VK_HUAWEI_subpass_shading device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_HUAWEI_subpass_shading device-level function pointers

---

## ash::extensions_generated::huawei::subpass_shading::Device

*Struct*

VK_HUAWEI_subpass_shading device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::huawei::subpass_shading::DeviceFn

*Struct*

Raw VK_HUAWEI_subpass_shading device-level function pointers

**Fields:**
- `get_device_subpass_shading_max_workgroup_size_huawei: PFN_vkGetDeviceSubpassShadingMaxWorkgroupSizeHUAWEI`
- `cmd_subpass_shading_huawei: PFN_vkCmdSubpassShadingHUAWEI`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



