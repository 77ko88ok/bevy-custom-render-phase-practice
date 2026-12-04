**ash > extensions_generated > ext > headless_surface**

# Module: extensions_generated::ext::headless_surface

## Contents

**Structs**

- [`Instance`](#instance) - VK_EXT_headless_surface instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_EXT_headless_surface instance-level function pointers

---

## ash::extensions_generated::ext::headless_surface::Instance

*Struct*

VK_EXT_headless_surface instance-level functions

**Methods:**

- `fn create_headless_surface(self: &Self, create_info: &vk::HeadlessSurfaceCreateInfoEXT, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::SurfaceKHR>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateHeadlessSurfaceEXT.html>
- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::headless_surface::InstanceFn

*Struct*

Raw VK_EXT_headless_surface instance-level function pointers

**Fields:**
- `create_headless_surface_ext: PFN_vkCreateHeadlessSurfaceEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



