**ash > extensions_generated > khr > external_memory_capabilities**

# Module: extensions_generated::khr::external_memory_capabilities

## Contents

**Structs**

- [`Instance`](#instance) - VK_KHR_external_memory_capabilities instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_KHR_external_memory_capabilities instance-level function pointers

---

## ash::extensions_generated::khr::external_memory_capabilities::Instance

*Struct*

VK_KHR_external_memory_capabilities instance-level functions

**Methods:**

- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::external_memory_capabilities::InstanceFn

*Struct*

Raw VK_KHR_external_memory_capabilities instance-level function pointers

**Fields:**
- `get_physical_device_external_buffer_properties_khr: PFN_vkGetPhysicalDeviceExternalBufferProperties`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



