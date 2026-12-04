**ash > extensions_generated > khr > get_physical_device_properties2**

# Module: extensions_generated::khr::get_physical_device_properties2

## Contents

**Structs**

- [`Instance`](#instance) - VK_KHR_get_physical_device_properties2 instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_KHR_get_physical_device_properties2 instance-level function pointers

---

## ash::extensions_generated::khr::get_physical_device_properties2::Instance

*Struct*

VK_KHR_get_physical_device_properties2 instance-level functions

**Methods:**

- `fn get_physical_device_features2(self: &Self, physical_device: vk::PhysicalDevice, features: & mut vk::PhysicalDeviceFeatures2KHR)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceFeatures2KHR.html>
- `fn get_physical_device_format_properties2(self: &Self, physical_device: vk::PhysicalDevice, format: vk::Format, format_properties: & mut vk::FormatProperties2KHR)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceFormatProperties2KHR.html>
- `fn get_physical_device_image_format_properties2(self: &Self, physical_device: vk::PhysicalDevice, image_format_info: &vk::PhysicalDeviceImageFormatInfo2KHR, image_format_properties: & mut vk::ImageFormatProperties2KHR) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceImageFormatProperties2KHR.html>
- `fn get_physical_device_memory_properties2(self: &Self, physical_device: vk::PhysicalDevice, memory_properties: & mut vk::PhysicalDeviceMemoryProperties2KHR)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceMemoryProperties2KHR.html>
- `fn get_physical_device_properties2(self: &Self, physical_device: vk::PhysicalDevice, properties: & mut vk::PhysicalDeviceProperties2KHR)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceProperties2KHR.html>
- `fn get_physical_device_queue_family_properties2_len(self: &Self, physical_device: vk::PhysicalDevice) -> usize` - Retrieve the number of elements to pass to [`get_physical_device_queue_family_properties2()`][Self::get_physical_device_queue_family_properties2()]
- `fn get_physical_device_queue_family_properties2(self: &Self, physical_device: vk::PhysicalDevice, out: & mut [vk::QueueFamilyProperties2KHR])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceQueueFamilyProperties2KHR.html>
- `fn get_physical_device_sparse_image_format_properties2_len(self: &Self, physical_device: vk::PhysicalDevice, format_info: &vk::PhysicalDeviceSparseImageFormatInfo2KHR) -> usize` - Retrieve the number of elements to pass to [`get_physical_device_sparse_image_format_properties2()`][Self::get_physical_device_sparse_image_format_properties2()]
- `fn get_physical_device_sparse_image_format_properties2(self: &Self, physical_device: vk::PhysicalDevice, format_info: &vk::PhysicalDeviceSparseImageFormatInfo2KHR, out: & mut [vk::SparseImageFormatProperties2KHR])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceSparseImageFormatProperties2KHR.html>
- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::get_physical_device_properties2::InstanceFn

*Struct*

Raw VK_KHR_get_physical_device_properties2 instance-level function pointers

**Fields:**
- `get_physical_device_features2_khr: PFN_vkGetPhysicalDeviceFeatures2`
- `get_physical_device_properties2_khr: PFN_vkGetPhysicalDeviceProperties2`
- `get_physical_device_format_properties2_khr: PFN_vkGetPhysicalDeviceFormatProperties2`
- `get_physical_device_image_format_properties2_khr: PFN_vkGetPhysicalDeviceImageFormatProperties2`
- `get_physical_device_queue_family_properties2_khr: PFN_vkGetPhysicalDeviceQueueFamilyProperties2`
- `get_physical_device_memory_properties2_khr: PFN_vkGetPhysicalDeviceMemoryProperties2`
- `get_physical_device_sparse_image_format_properties2_khr: PFN_vkGetPhysicalDeviceSparseImageFormatProperties2`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



