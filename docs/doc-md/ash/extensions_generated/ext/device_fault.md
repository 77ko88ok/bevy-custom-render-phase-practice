**ash > extensions_generated > ext > device_fault**

# Module: extensions_generated::ext::device_fault

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_device_fault device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_device_fault device-level function pointers

---

## ash::extensions_generated::ext::device_fault::Device

*Struct*

VK_EXT_device_fault device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::device_fault::DeviceFn

*Struct*

Raw VK_EXT_device_fault device-level function pointers

**Fields:**
- `get_device_fault_info_ext: PFN_vkGetDeviceFaultInfoEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



