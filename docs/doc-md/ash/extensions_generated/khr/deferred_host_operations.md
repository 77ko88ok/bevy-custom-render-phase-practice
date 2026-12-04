**ash > extensions_generated > khr > deferred_host_operations**

# Module: extensions_generated::khr::deferred_host_operations

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_deferred_host_operations device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_deferred_host_operations device-level function pointers

---

## ash::extensions_generated::khr::deferred_host_operations::Device

*Struct*

VK_KHR_deferred_host_operations device-level functions

**Methods:**

- `fn create_deferred_operation(self: &Self, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::DeferredOperationKHR>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateDeferredOperationKHR.html>
- `fn deferred_operation_join(self: &Self, operation: vk::DeferredOperationKHR) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDeferredOperationJoinKHR.html>
- `fn destroy_deferred_operation(self: &Self, operation: vk::DeferredOperationKHR, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyDeferredOperationKHR.html>
- `fn get_deferred_operation_max_concurrency(self: &Self, operation: vk::DeferredOperationKHR) -> u32` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDeferredOperationMaxConcurrencyKHR.html>
- `fn get_deferred_operation_result(self: &Self, operation: vk::DeferredOperationKHR) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDeferredOperationResultKHR.html>
- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::deferred_host_operations::DeviceFn

*Struct*

Raw VK_KHR_deferred_host_operations device-level function pointers

**Fields:**
- `create_deferred_operation_khr: PFN_vkCreateDeferredOperationKHR`
- `destroy_deferred_operation_khr: PFN_vkDestroyDeferredOperationKHR`
- `get_deferred_operation_max_concurrency_khr: PFN_vkGetDeferredOperationMaxConcurrencyKHR`
- `get_deferred_operation_result_khr: PFN_vkGetDeferredOperationResultKHR`
- `deferred_operation_join_khr: PFN_vkDeferredOperationJoinKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



