**ash > extensions_generated > khr > shared_presentable_image**

# Module: extensions_generated::khr::shared_presentable_image

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_shared_presentable_image device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_shared_presentable_image device-level function pointers

---

## ash::extensions_generated::khr::shared_presentable_image::Device

*Struct*

VK_KHR_shared_presentable_image device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::shared_presentable_image::DeviceFn

*Struct*

Raw VK_KHR_shared_presentable_image device-level function pointers

**Fields:**
- `get_swapchain_status_khr: PFN_vkGetSwapchainStatusKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



