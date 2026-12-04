**ash > extensions_generated > khr > timeline_semaphore**

# Module: extensions_generated::khr::timeline_semaphore

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_timeline_semaphore device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_timeline_semaphore device-level function pointers

---

## ash::extensions_generated::khr::timeline_semaphore::Device

*Struct*

VK_KHR_timeline_semaphore device-level functions

**Methods:**

- `fn get_semaphore_counter_value(self: &Self, semaphore: vk::Semaphore) -> VkResult<u64>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetSemaphoreCounterValue.html>
- `fn wait_semaphores(self: &Self, wait_info: &vk::SemaphoreWaitInfo, timeout: u64) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkWaitSemaphores.html>
- `fn signal_semaphore(self: &Self, signal_info: &vk::SemaphoreSignalInfo) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkSignalSemaphore.html>
- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::timeline_semaphore::DeviceFn

*Struct*

Raw VK_KHR_timeline_semaphore device-level function pointers

**Fields:**
- `get_semaphore_counter_value_khr: PFN_vkGetSemaphoreCounterValue`
- `wait_semaphores_khr: PFN_vkWaitSemaphores`
- `signal_semaphore_khr: PFN_vkSignalSemaphore`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



