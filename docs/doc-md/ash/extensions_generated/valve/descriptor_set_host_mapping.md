**ash > extensions_generated > valve > descriptor_set_host_mapping**

# Module: extensions_generated::valve::descriptor_set_host_mapping

## Contents

**Structs**

- [`Device`](#device) - VK_VALVE_descriptor_set_host_mapping device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_VALVE_descriptor_set_host_mapping device-level function pointers

---

## ash::extensions_generated::valve::descriptor_set_host_mapping::Device

*Struct*

VK_VALVE_descriptor_set_host_mapping device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::valve::descriptor_set_host_mapping::DeviceFn

*Struct*

Raw VK_VALVE_descriptor_set_host_mapping device-level function pointers

**Fields:**
- `get_descriptor_set_layout_host_mapping_info_valve: PFN_vkGetDescriptorSetLayoutHostMappingInfoVALVE`
- `get_descriptor_set_host_mapping_valve: PFN_vkGetDescriptorSetHostMappingVALVE`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



