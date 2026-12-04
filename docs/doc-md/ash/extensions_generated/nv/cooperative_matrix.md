**ash > extensions_generated > nv > cooperative_matrix**

# Module: extensions_generated::nv::cooperative_matrix

## Contents

**Structs**

- [`Instance`](#instance) - VK_NV_cooperative_matrix instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_NV_cooperative_matrix instance-level function pointers

---

## ash::extensions_generated::nv::cooperative_matrix::Instance

*Struct*

VK_NV_cooperative_matrix instance-level functions

**Methods:**

- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::nv::cooperative_matrix::InstanceFn

*Struct*

Raw VK_NV_cooperative_matrix instance-level function pointers

**Fields:**
- `get_physical_device_cooperative_matrix_properties_nv: PFN_vkGetPhysicalDeviceCooperativeMatrixPropertiesNV`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



