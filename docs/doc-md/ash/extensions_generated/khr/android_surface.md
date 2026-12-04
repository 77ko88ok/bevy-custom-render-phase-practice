**ash > extensions_generated > khr > android_surface**

# Module: extensions_generated::khr::android_surface

## Contents

**Structs**

- [`Instance`](#instance) - VK_KHR_android_surface instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_KHR_android_surface instance-level function pointers

---

## ash::extensions_generated::khr::android_surface::Instance

*Struct*

VK_KHR_android_surface instance-level functions

**Methods:**

- `fn create_android_surface(self: &Self, create_info: &vk::AndroidSurfaceCreateInfoKHR, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::SurfaceKHR>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateAndroidSurfaceKHR.html>
- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::android_surface::InstanceFn

*Struct*

Raw VK_KHR_android_surface instance-level function pointers

**Fields:**
- `create_android_surface_khr: PFN_vkCreateAndroidSurfaceKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



