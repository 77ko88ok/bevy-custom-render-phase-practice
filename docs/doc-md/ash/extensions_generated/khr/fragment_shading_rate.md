**ash > extensions_generated > khr > fragment_shading_rate**

# Module: extensions_generated::khr::fragment_shading_rate

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_fragment_shading_rate device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_fragment_shading_rate device-level function pointers
- [`Instance`](#instance) - VK_KHR_fragment_shading_rate instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_KHR_fragment_shading_rate instance-level function pointers

---

## ash::extensions_generated::khr::fragment_shading_rate::Device

*Struct*

VK_KHR_fragment_shading_rate device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::fragment_shading_rate::DeviceFn

*Struct*

Raw VK_KHR_fragment_shading_rate device-level function pointers

**Fields:**
- `cmd_set_fragment_shading_rate_khr: PFN_vkCmdSetFragmentShadingRateKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::fragment_shading_rate::Instance

*Struct*

VK_KHR_fragment_shading_rate instance-level functions

**Methods:**

- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::fragment_shading_rate::InstanceFn

*Struct*

Raw VK_KHR_fragment_shading_rate instance-level function pointers

**Fields:**
- `get_physical_device_fragment_shading_rates_khr: PFN_vkGetPhysicalDeviceFragmentShadingRatesKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



