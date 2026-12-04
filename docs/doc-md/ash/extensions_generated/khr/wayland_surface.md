**ash > extensions_generated > khr > wayland_surface**

# Module: extensions_generated::khr::wayland_surface

## Contents

**Structs**

- [`Instance`](#instance) - VK_KHR_wayland_surface instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_KHR_wayland_surface instance-level function pointers

---

## ash::extensions_generated::khr::wayland_surface::Instance

*Struct*

VK_KHR_wayland_surface instance-level functions

**Methods:**

- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`
- `fn create_wayland_surface(self: &Self, create_info: &vk::WaylandSurfaceCreateInfoKHR, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::SurfaceKHR>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateWaylandSurfaceKHR.html>
- `fn get_physical_device_wayland_presentation_support(self: &Self, physical_device: vk::PhysicalDevice, queue_family_index: u32, wl_display: & mut vk::wl_display) -> bool` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceWaylandPresentationSupportKHR.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::wayland_surface::InstanceFn

*Struct*

Raw VK_KHR_wayland_surface instance-level function pointers

**Fields:**
- `create_wayland_surface_khr: PFN_vkCreateWaylandSurfaceKHR`
- `get_physical_device_wayland_presentation_support_khr: PFN_vkGetPhysicalDeviceWaylandPresentationSupportKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



