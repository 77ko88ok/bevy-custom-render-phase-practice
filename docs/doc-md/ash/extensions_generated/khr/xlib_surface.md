**ash > extensions_generated > khr > xlib_surface**

# Module: extensions_generated::khr::xlib_surface

## Contents

**Structs**

- [`Instance`](#instance) - VK_KHR_xlib_surface instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_KHR_xlib_surface instance-level function pointers

---

## ash::extensions_generated::khr::xlib_surface::Instance

*Struct*

VK_KHR_xlib_surface instance-level functions

**Methods:**

- `fn create_xlib_surface(self: &Self, create_info: &vk::XlibSurfaceCreateInfoKHR, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::SurfaceKHR>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateXlibSurfaceKHR.html>
- `fn get_physical_device_xlib_presentation_support(self: &Self, physical_device: vk::PhysicalDevice, queue_family_index: u32, display: *mut vk::Display, visual_id: vk::VisualID) -> bool` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceXlibPresentationSupportKHR.html>
- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::xlib_surface::InstanceFn

*Struct*

Raw VK_KHR_xlib_surface instance-level function pointers

**Fields:**
- `create_xlib_surface_khr: PFN_vkCreateXlibSurfaceKHR`
- `get_physical_device_xlib_presentation_support_khr: PFN_vkGetPhysicalDeviceXlibPresentationSupportKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



