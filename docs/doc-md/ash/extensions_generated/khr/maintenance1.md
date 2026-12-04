**ash > extensions_generated > khr > maintenance1**

# Module: extensions_generated::khr::maintenance1

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_maintenance1 device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_maintenance1 device-level function pointers

---

## ash::extensions_generated::khr::maintenance1::Device

*Struct*

VK_KHR_maintenance1 device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn trim_command_pool(self: &Self, command_pool: vk::CommandPool, flags: vk::CommandPoolTrimFlagsKHR)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkTrimCommandPoolKHR.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::maintenance1::DeviceFn

*Struct*

Raw VK_KHR_maintenance1 device-level function pointers

**Fields:**
- `trim_command_pool_khr: PFN_vkTrimCommandPool`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



