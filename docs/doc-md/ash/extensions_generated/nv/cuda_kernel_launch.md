**ash > extensions_generated > nv > cuda_kernel_launch**

# Module: extensions_generated::nv::cuda_kernel_launch

## Contents

**Structs**

- [`Device`](#device) - VK_NV_cuda_kernel_launch device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_NV_cuda_kernel_launch device-level function pointers

---

## ash::extensions_generated::nv::cuda_kernel_launch::Device

*Struct*

VK_NV_cuda_kernel_launch device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn create_cuda_module(self: &Self, create_info: &vk::CudaModuleCreateInfoNV, allocator: Option<&vk::AllocationCallbacks>) -> VkResult<vk::CudaModuleNV>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateCudaModuleNV.html>
- `fn get_cuda_module_cache(self: &Self, module: vk::CudaModuleNV) -> VkResult<Vec<u8>>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetCudaModuleCacheNV.html>
- `fn create_cuda_function(self: &Self, create_info: &vk::CudaFunctionCreateInfoNV, allocator: Option<&vk::AllocationCallbacks>) -> VkResult<vk::CudaFunctionNV>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateCudaFunctionNV.html>
- `fn destroy_cuda_module(self: &Self, module: vk::CudaModuleNV, allocator: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyCudaModuleNV.html>
- `fn destroy_cuda_function(self: &Self, function: vk::CudaFunctionNV, allocator: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyCudaFunctionNV.html>
- `fn cmd_cuda_launch_kernel(self: &Self, command_buffer: vk::CommandBuffer, launch_info: &vk::CudaLaunchInfoNV)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdCudaLaunchKernelNV.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::nv::cuda_kernel_launch::DeviceFn

*Struct*

Raw VK_NV_cuda_kernel_launch device-level function pointers

**Fields:**
- `create_cuda_module_nv: PFN_vkCreateCudaModuleNV`
- `get_cuda_module_cache_nv: PFN_vkGetCudaModuleCacheNV`
- `create_cuda_function_nv: PFN_vkCreateCudaFunctionNV`
- `destroy_cuda_module_nv: PFN_vkDestroyCudaModuleNV`
- `destroy_cuda_function_nv: PFN_vkDestroyCudaFunctionNV`
- `cmd_cuda_launch_kernel_nv: PFN_vkCmdCudaLaunchKernelNV`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



