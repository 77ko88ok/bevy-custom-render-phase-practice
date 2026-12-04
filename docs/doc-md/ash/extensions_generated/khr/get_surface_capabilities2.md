**ash > extensions_generated > khr > get_surface_capabilities2**

# Module: extensions_generated::khr::get_surface_capabilities2

## Contents

**Structs**

- [`Instance`](#instance) - VK_KHR_get_surface_capabilities2 instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_KHR_get_surface_capabilities2 instance-level function pointers

---

## ash::extensions_generated::khr::get_surface_capabilities2::Instance

*Struct*

VK_KHR_get_surface_capabilities2 instance-level functions

**Methods:**

- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`
- `fn get_physical_device_surface_capabilities2(self: &Self, physical_device: vk::PhysicalDevice, surface_info: &vk::PhysicalDeviceSurfaceInfo2KHR, surface_capabilities: & mut vk::SurfaceCapabilities2KHR) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceSurfaceCapabilities2KHR.html>
- `fn get_physical_device_surface_formats2_len(self: &Self, physical_device: vk::PhysicalDevice, surface_info: &vk::PhysicalDeviceSurfaceInfo2KHR) -> VkResult<usize>` - Retrieve the number of elements to pass to [`get_physical_device_surface_formats2()`][Self::get_physical_device_surface_formats2()]
- `fn get_physical_device_surface_formats2(self: &Self, physical_device: vk::PhysicalDevice, surface_info: &vk::PhysicalDeviceSurfaceInfo2KHR, out: & mut [vk::SurfaceFormat2KHR]) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceSurfaceFormats2KHR.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::get_surface_capabilities2::InstanceFn

*Struct*

Raw VK_KHR_get_surface_capabilities2 instance-level function pointers

**Fields:**
- `get_physical_device_surface_capabilities2_khr: PFN_vkGetPhysicalDeviceSurfaceCapabilities2KHR`
- `get_physical_device_surface_formats2_khr: PFN_vkGetPhysicalDeviceSurfaceFormats2KHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



