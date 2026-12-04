**ash > extensions_generated > ext > acquire_drm_display**

# Module: extensions_generated::ext::acquire_drm_display

## Contents

**Structs**

- [`Instance`](#instance) - VK_EXT_acquire_drm_display instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_EXT_acquire_drm_display instance-level function pointers

---

## ash::extensions_generated::ext::acquire_drm_display::Instance

*Struct*

VK_EXT_acquire_drm_display instance-level functions

**Methods:**

- `fn acquire_drm_display(self: &Self, physical_device: vk::PhysicalDevice, drm_fd: i32, display: vk::DisplayKHR) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkAcquireDrmDisplayEXT.html>
- `fn get_drm_display(self: &Self, physical_device: vk::PhysicalDevice, drm_fd: i32, connector_id: u32) -> VkResult<vk::DisplayKHR>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDrmDisplayEXT.html>
- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::acquire_drm_display::InstanceFn

*Struct*

Raw VK_EXT_acquire_drm_display instance-level function pointers

**Fields:**
- `acquire_drm_display_ext: PFN_vkAcquireDrmDisplayEXT`
- `get_drm_display_ext: PFN_vkGetDrmDisplayEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



