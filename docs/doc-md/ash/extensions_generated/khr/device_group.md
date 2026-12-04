**ash > extensions_generated > khr > device_group**

# Module: extensions_generated::khr::device_group

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_device_group device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_device_group device-level function pointers
- [`Instance`](#instance) - VK_KHR_device_group instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_KHR_device_group instance-level function pointers

---

## ash::extensions_generated::khr::device_group::Device

*Struct*

VK_KHR_device_group device-level functions

**Methods:**

- `fn get_device_group_peer_memory_features(self: &Self, heap_index: u32, local_device_index: u32, remote_device_index: u32) -> vk::PeerMemoryFeatureFlags` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDeviceGroupPeerMemoryFeaturesKHR.html>
- `fn cmd_set_device_mask(self: &Self, command_buffer: vk::CommandBuffer, device_mask: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetDeviceMaskKHR.html>
- `fn cmd_dispatch_base(self: &Self, command_buffer: vk::CommandBuffer, base_group: (u32, u32, u32), group_count: (u32, u32, u32))` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdDispatchBaseKHR.html>
- `fn get_device_group_present_capabilities(self: &Self, device_group_present_capabilities: & mut vk::DeviceGroupPresentCapabilitiesKHR) -> VkResult<()>` - Requires [`VK_KHR_surface`] to be enabled.
- `fn get_device_group_surface_present_modes(self: &Self, surface: vk::SurfaceKHR) -> VkResult<vk::DeviceGroupPresentModeFlagsKHR>` - Requires [`VK_KHR_surface`] to be enabled.
- `fn acquire_next_image2(self: &Self, acquire_info: &vk::AcquireNextImageInfoKHR) -> VkResult<(u32, bool)>` - On success, returns the next image's index and whether the swapchain is suboptimal for the surface.
- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::device_group::DeviceFn

*Struct*

Raw VK_KHR_device_group device-level function pointers

**Fields:**
- `get_device_group_peer_memory_features_khr: PFN_vkGetDeviceGroupPeerMemoryFeatures`
- `cmd_set_device_mask_khr: PFN_vkCmdSetDeviceMask`
- `cmd_dispatch_base_khr: PFN_vkCmdDispatchBase`
- `get_device_group_present_capabilities_khr: PFN_vkGetDeviceGroupPresentCapabilitiesKHR`
- `get_device_group_surface_present_modes_khr: PFN_vkGetDeviceGroupSurfacePresentModesKHR`
- `acquire_next_image2_khr: PFN_vkAcquireNextImage2KHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::device_group::Instance

*Struct*

VK_KHR_device_group instance-level functions

**Methods:**

- `fn get_physical_device_present_rectangles(self: &Self, physical_device: vk::PhysicalDevice, surface: vk::SurfaceKHR) -> VkResult<Vec<vk::Rect2D>>` - Requires [`VK_KHR_surface`] to be enabled.
- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::device_group::InstanceFn

*Struct*

Raw VK_KHR_device_group instance-level function pointers

**Fields:**
- `get_physical_device_present_rectangles_khr: PFN_vkGetPhysicalDevicePresentRectanglesKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



