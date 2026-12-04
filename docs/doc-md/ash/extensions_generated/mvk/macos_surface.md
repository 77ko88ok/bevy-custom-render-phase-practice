**ash > extensions_generated > mvk > macos_surface**

# Module: extensions_generated::mvk::macos_surface

## Contents

**Structs**

- [`Instance`](#instance) - VK_MVK_macos_surface instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_MVK_macos_surface instance-level function pointers

---

## ash::extensions_generated::mvk::macos_surface::Instance

*Struct*

VK_MVK_macos_surface instance-level functions

**Methods:**

- `fn create_mac_os_surface(self: &Self, create_info: &vk::MacOSSurfaceCreateInfoMVK, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::SurfaceKHR>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateMacOSSurfaceMVK.html>
- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::mvk::macos_surface::InstanceFn

*Struct*

Raw VK_MVK_macos_surface instance-level function pointers

**Fields:**
- `create_mac_os_surface_mvk: PFN_vkCreateMacOSSurfaceMVK`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



