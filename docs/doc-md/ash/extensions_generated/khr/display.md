**ash > extensions_generated > khr > display**

# Module: extensions_generated::khr::display

## Contents

**Structs**

- [`Instance`](#instance) - VK_KHR_display instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_KHR_display instance-level function pointers

---

## ash::extensions_generated::khr::display::Instance

*Struct*

VK_KHR_display instance-level functions

**Methods:**

- `fn get_physical_device_display_properties(self: &Self, physical_device: vk::PhysicalDevice) -> VkResult<Vec<vk::DisplayPropertiesKHR>>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceDisplayPropertiesKHR.html>
- `fn get_physical_device_display_plane_properties(self: &Self, physical_device: vk::PhysicalDevice) -> VkResult<Vec<vk::DisplayPlanePropertiesKHR>>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceDisplayPlanePropertiesKHR.html>
- `fn get_display_plane_supported_displays(self: &Self, physical_device: vk::PhysicalDevice, plane_index: u32) -> VkResult<Vec<vk::DisplayKHR>>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDisplayPlaneSupportedDisplaysKHR.html>
- `fn get_display_mode_properties(self: &Self, physical_device: vk::PhysicalDevice, display: vk::DisplayKHR) -> VkResult<Vec<vk::DisplayModePropertiesKHR>>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDisplayModePropertiesKHR.html>
- `fn create_display_mode(self: &Self, physical_device: vk::PhysicalDevice, display: vk::DisplayKHR, create_info: &vk::DisplayModeCreateInfoKHR, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::DisplayModeKHR>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateDisplayModeKHR.html>
- `fn get_display_plane_capabilities(self: &Self, physical_device: vk::PhysicalDevice, mode: vk::DisplayModeKHR, plane_index: u32) -> VkResult<vk::DisplayPlaneCapabilitiesKHR>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDisplayPlaneCapabilitiesKHR.html>
- `fn create_display_plane_surface(self: &Self, create_info: &vk::DisplaySurfaceCreateInfoKHR, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::SurfaceKHR>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateDisplayPlaneSurfaceKHR.html>
- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::display::InstanceFn

*Struct*

Raw VK_KHR_display instance-level function pointers

**Fields:**
- `get_physical_device_display_properties_khr: PFN_vkGetPhysicalDeviceDisplayPropertiesKHR`
- `get_physical_device_display_plane_properties_khr: PFN_vkGetPhysicalDeviceDisplayPlanePropertiesKHR`
- `get_display_plane_supported_displays_khr: PFN_vkGetDisplayPlaneSupportedDisplaysKHR`
- `get_display_mode_properties_khr: PFN_vkGetDisplayModePropertiesKHR`
- `create_display_mode_khr: PFN_vkCreateDisplayModeKHR`
- `get_display_plane_capabilities_khr: PFN_vkGetDisplayPlaneCapabilitiesKHR`
- `create_display_plane_surface_khr: PFN_vkCreateDisplayPlaneSurfaceKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



