**ash > extensions_generated > khr > win32_surface**

# Module: extensions_generated::khr::win32_surface

## Contents

**Structs**

- [`Instance`](#instance) - VK_KHR_win32_surface instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_KHR_win32_surface instance-level function pointers

---

## ash::extensions_generated::khr::win32_surface::Instance

*Struct*

VK_KHR_win32_surface instance-level functions

**Methods:**

- `fn create_win32_surface(self: &Self, create_info: &vk::Win32SurfaceCreateInfoKHR, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::SurfaceKHR>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateWin32SurfaceKHR.html>
- `fn get_physical_device_win32_presentation_support(self: &Self, physical_device: vk::PhysicalDevice, queue_family_index: u32) -> bool` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceWin32PresentationSupportKHR.html>
- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::win32_surface::InstanceFn

*Struct*

Raw VK_KHR_win32_surface instance-level function pointers

**Fields:**
- `create_win32_surface_khr: PFN_vkCreateWin32SurfaceKHR`
- `get_physical_device_win32_presentation_support_khr: PFN_vkGetPhysicalDeviceWin32PresentationSupportKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



