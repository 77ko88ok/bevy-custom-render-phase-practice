**ash > extensions_generated > nv > external_memory_capabilities**

# Module: extensions_generated::nv::external_memory_capabilities

## Contents

**Structs**

- [`Instance`](#instance) - VK_NV_external_memory_capabilities instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_NV_external_memory_capabilities instance-level function pointers

---

## ash::extensions_generated::nv::external_memory_capabilities::Instance

*Struct*

VK_NV_external_memory_capabilities instance-level functions

**Methods:**

- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::nv::external_memory_capabilities::InstanceFn

*Struct*

Raw VK_NV_external_memory_capabilities instance-level function pointers

**Fields:**
- `get_physical_device_external_image_format_properties_nv: PFN_vkGetPhysicalDeviceExternalImageFormatPropertiesNV`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



