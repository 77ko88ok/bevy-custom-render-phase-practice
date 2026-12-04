**ash > extensions_generated > nvx > binary_import**

# Module: extensions_generated::nvx::binary_import

## Contents

**Structs**

- [`Device`](#device) - VK_NVX_binary_import device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_NVX_binary_import device-level function pointers

---

## ash::extensions_generated::nvx::binary_import::Device

*Struct*

VK_NVX_binary_import device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::nvx::binary_import::DeviceFn

*Struct*

Raw VK_NVX_binary_import device-level function pointers

**Fields:**
- `create_cu_module_nvx: PFN_vkCreateCuModuleNVX`
- `create_cu_function_nvx: PFN_vkCreateCuFunctionNVX`
- `destroy_cu_module_nvx: PFN_vkDestroyCuModuleNVX`
- `destroy_cu_function_nvx: PFN_vkDestroyCuFunctionNVX`
- `cmd_cu_launch_kernel_nvx: PFN_vkCmdCuLaunchKernelNVX`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



