**ash > extensions_generated > nv > external_memory_rdma**

# Module: extensions_generated::nv::external_memory_rdma

## Contents

**Structs**

- [`Device`](#device) - VK_NV_external_memory_rdma device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_NV_external_memory_rdma device-level function pointers

---

## ash::extensions_generated::nv::external_memory_rdma::Device

*Struct*

VK_NV_external_memory_rdma device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::nv::external_memory_rdma::DeviceFn

*Struct*

Raw VK_NV_external_memory_rdma device-level function pointers

**Fields:**
- `get_memory_remote_address_nv: PFN_vkGetMemoryRemoteAddressNV`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



