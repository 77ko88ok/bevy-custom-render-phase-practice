**ash > extensions_generated > khr > swapchain**

# Module: extensions_generated::khr::swapchain

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_swapchain device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_swapchain device-level function pointers
- [`Instance`](#instance) - VK_KHR_swapchain instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_KHR_swapchain instance-level function pointers

---

## ash::extensions_generated::khr::swapchain::Device

*Struct*

VK_KHR_swapchain device-level functions

**Methods:**

- `fn create_swapchain(self: &Self, create_info: &vk::SwapchainCreateInfoKHR, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::SwapchainKHR>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateSwapchainKHR.html>
- `fn destroy_swapchain(self: &Self, swapchain: vk::SwapchainKHR, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroySwapchainKHR.html>
- `fn get_swapchain_images(self: &Self, swapchain: vk::SwapchainKHR) -> VkResult<Vec<vk::Image>>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetSwapchainImagesKHR.html>
- `fn acquire_next_image(self: &Self, swapchain: vk::SwapchainKHR, timeout: u64, semaphore: vk::Semaphore, fence: vk::Fence) -> VkResult<(u32, bool)>` - On success, returns the next image's index and whether the swapchain is suboptimal for the surface.
- `fn queue_present(self: &Self, queue: vk::Queue, present_info: &vk::PresentInfoKHR) -> VkResult<bool>` - On success, returns whether the swapchain is suboptimal for the surface.
- `fn get_device_group_present_capabilities(self: &Self, device_group_present_capabilities: & mut vk::DeviceGroupPresentCapabilitiesKHR) -> VkResult<()>` - Only available since [Vulkan 1.1].
- `fn get_device_group_surface_present_modes(self: &Self, surface: vk::SurfaceKHR) -> VkResult<vk::DeviceGroupPresentModeFlagsKHR>` - Only available since [Vulkan 1.1].
- `fn acquire_next_image2(self: &Self, acquire_info: &vk::AcquireNextImageInfoKHR) -> VkResult<(u32, bool)>` - On success, returns the next image's index and whether the swapchain is suboptimal for the surface.
- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::swapchain::DeviceFn

*Struct*

Raw VK_KHR_swapchain device-level function pointers

**Fields:**
- `create_swapchain_khr: PFN_vkCreateSwapchainKHR`
- `destroy_swapchain_khr: PFN_vkDestroySwapchainKHR`
- `get_swapchain_images_khr: PFN_vkGetSwapchainImagesKHR`
- `acquire_next_image_khr: PFN_vkAcquireNextImageKHR`
- `queue_present_khr: PFN_vkQueuePresentKHR`
- `get_device_group_present_capabilities_khr: PFN_vkGetDeviceGroupPresentCapabilitiesKHR`
- `get_device_group_surface_present_modes_khr: PFN_vkGetDeviceGroupSurfacePresentModesKHR`
- `acquire_next_image2_khr: PFN_vkAcquireNextImage2KHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::swapchain::Instance

*Struct*

VK_KHR_swapchain instance-level functions

**Methods:**

- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`
- `fn get_physical_device_present_rectangles(self: &Self, physical_device: vk::PhysicalDevice, surface: vk::SurfaceKHR) -> VkResult<Vec<vk::Rect2D>>` - Only available since [Vulkan 1.1].

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::swapchain::InstanceFn

*Struct*

Raw VK_KHR_swapchain instance-level function pointers

**Fields:**
- `get_physical_device_present_rectangles_khr: PFN_vkGetPhysicalDevicePresentRectanglesKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



