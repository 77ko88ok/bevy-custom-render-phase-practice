**ash > extensions_generated > ext > full_screen_exclusive**

# Module: extensions_generated::ext::full_screen_exclusive

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_full_screen_exclusive device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_full_screen_exclusive device-level function pointers
- [`Instance`](#instance) - VK_EXT_full_screen_exclusive instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_EXT_full_screen_exclusive instance-level function pointers

---

## ash::extensions_generated::ext::full_screen_exclusive::Device

*Struct*

VK_EXT_full_screen_exclusive device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn acquire_full_screen_exclusive_mode(self: &Self, swapchain: vk::SwapchainKHR) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkAcquireFullScreenExclusiveModeEXT.html>
- `fn release_full_screen_exclusive_mode(self: &Self, swapchain: vk::SwapchainKHR) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkReleaseFullScreenExclusiveModeEXT.html>
- `fn get_device_group_surface_present_modes2(self: &Self, surface_info: &vk::PhysicalDeviceSurfaceInfo2KHR) -> VkResult<vk::DeviceGroupPresentModeFlagsKHR>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDeviceGroupSurfacePresentModes2EXT.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::full_screen_exclusive::DeviceFn

*Struct*

Raw VK_EXT_full_screen_exclusive device-level function pointers

**Fields:**
- `acquire_full_screen_exclusive_mode_ext: PFN_vkAcquireFullScreenExclusiveModeEXT`
- `release_full_screen_exclusive_mode_ext: PFN_vkReleaseFullScreenExclusiveModeEXT`
- `get_device_group_surface_present_modes2_ext: PFN_vkGetDeviceGroupSurfacePresentModes2EXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::full_screen_exclusive::Instance

*Struct*

VK_EXT_full_screen_exclusive instance-level functions

**Methods:**

- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`
- `fn get_physical_device_surface_present_modes2(self: &Self, physical_device: vk::PhysicalDevice, surface_info: &vk::PhysicalDeviceSurfaceInfo2KHR) -> VkResult<Vec<vk::PresentModeKHR>>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceSurfacePresentModes2EXT.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::full_screen_exclusive::InstanceFn

*Struct*

Raw VK_EXT_full_screen_exclusive instance-level function pointers

**Fields:**
- `get_physical_device_surface_present_modes2_ext: PFN_vkGetPhysicalDeviceSurfacePresentModes2EXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



