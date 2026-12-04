**ash > extensions_generated > khr > surface**

# Module: extensions_generated::khr::surface

## Contents

**Structs**

- [`Instance`](#instance) - VK_KHR_surface instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_KHR_surface instance-level function pointers

---

## ash::extensions_generated::khr::surface::Instance

*Struct*

VK_KHR_surface instance-level functions

**Methods:**

- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`
- `fn get_physical_device_surface_support(self: &Self, physical_device: vk::PhysicalDevice, queue_family_index: u32, surface: vk::SurfaceKHR) -> VkResult<bool>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceSurfaceSupportKHR.html>
- `fn get_physical_device_surface_present_modes(self: &Self, physical_device: vk::PhysicalDevice, surface: vk::SurfaceKHR) -> VkResult<Vec<vk::PresentModeKHR>>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceSurfacePresentModesKHR.html>
- `fn get_physical_device_surface_capabilities(self: &Self, physical_device: vk::PhysicalDevice, surface: vk::SurfaceKHR) -> VkResult<vk::SurfaceCapabilitiesKHR>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceSurfaceCapabilitiesKHR.html>
- `fn get_physical_device_surface_formats(self: &Self, physical_device: vk::PhysicalDevice, surface: vk::SurfaceKHR) -> VkResult<Vec<vk::SurfaceFormatKHR>>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceSurfaceFormatsKHR.html>
- `fn destroy_surface(self: &Self, surface: vk::SurfaceKHR, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroySurfaceKHR.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::surface::InstanceFn

*Struct*

Raw VK_KHR_surface instance-level function pointers

**Fields:**
- `destroy_surface_khr: PFN_vkDestroySurfaceKHR`
- `get_physical_device_surface_support_khr: PFN_vkGetPhysicalDeviceSurfaceSupportKHR`
- `get_physical_device_surface_capabilities_khr: PFN_vkGetPhysicalDeviceSurfaceCapabilitiesKHR`
- `get_physical_device_surface_formats_khr: PFN_vkGetPhysicalDeviceSurfaceFormatsKHR`
- `get_physical_device_surface_present_modes_khr: PFN_vkGetPhysicalDeviceSurfacePresentModesKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



