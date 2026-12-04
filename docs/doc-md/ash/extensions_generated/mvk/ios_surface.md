**ash > extensions_generated > mvk > ios_surface**

# Module: extensions_generated::mvk::ios_surface

## Contents

**Structs**

- [`Instance`](#instance) - VK_MVK_ios_surface instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_MVK_ios_surface instance-level function pointers

---

## ash::extensions_generated::mvk::ios_surface::Instance

*Struct*

VK_MVK_ios_surface instance-level functions

**Methods:**

- `fn create_ios_surface(self: &Self, create_info: &vk::IOSSurfaceCreateInfoMVK, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::SurfaceKHR>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateIOSSurfaceMVK.html>
- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::mvk::ios_surface::InstanceFn

*Struct*

Raw VK_MVK_ios_surface instance-level function pointers

**Fields:**
- `create_ios_surface_mvk: PFN_vkCreateIOSSurfaceMVK`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



