**ash > extensions_generated > khr > xcb_surface**

# Module: extensions_generated::khr::xcb_surface

## Contents

**Structs**

- [`Instance`](#instance) - VK_KHR_xcb_surface instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_KHR_xcb_surface instance-level function pointers

---

## ash::extensions_generated::khr::xcb_surface::Instance

*Struct*

VK_KHR_xcb_surface instance-level functions

**Methods:**

- `fn create_xcb_surface(self: &Self, create_info: &vk::XcbSurfaceCreateInfoKHR, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::SurfaceKHR>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateXcbSurfaceKHR.html>
- `fn get_physical_device_xcb_presentation_support(self: &Self, physical_device: vk::PhysicalDevice, queue_family_index: u32, connection: & mut vk::xcb_connection_t, visual_id: vk::xcb_visualid_t) -> bool` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceXcbPresentationSupportKHR.html>
- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::xcb_surface::InstanceFn

*Struct*

Raw VK_KHR_xcb_surface instance-level function pointers

**Fields:**
- `create_xcb_surface_khr: PFN_vkCreateXcbSurfaceKHR`
- `get_physical_device_xcb_presentation_support_khr: PFN_vkGetPhysicalDeviceXcbPresentationSupportKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



