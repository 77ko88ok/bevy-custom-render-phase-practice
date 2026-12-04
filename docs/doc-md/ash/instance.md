**ash > instance**

# Module: instance

## Contents

**Structs**

- [`Instance`](#instance) - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/VkInstance.html>

---

## ash::instance::Instance

*Struct*

<https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/VkInstance.html>

**Methods:**

- `fn fp_v1_0(self: &Self) -> &crate::InstanceFnV1_0`
- `fn create_device(self: &Self, physical_device: vk::PhysicalDevice, create_info: &vk::DeviceCreateInfo, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<Device>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateDevice.html>
- `fn get_device_proc_addr(self: &Self, device: vk::Device, p_name: *const ffi::c_char) -> vk::PFN_vkVoidFunction` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDeviceProcAddr.html>
- `fn destroy_instance(self: &Self, allocation_callbacks: Option<&vk::AllocationCallbacks>)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkDestroyInstance.html>
- `fn get_physical_device_format_properties(self: &Self, physical_device: vk::PhysicalDevice, format: vk::Format) -> vk::FormatProperties` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceFormatProperties.html>
- `fn get_physical_device_image_format_properties(self: &Self, physical_device: vk::PhysicalDevice, format: vk::Format, typ: vk::ImageType, tiling: vk::ImageTiling, usage: vk::ImageUsageFlags, flags: vk::ImageCreateFlags) -> VkResult<vk::ImageFormatProperties>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceImageFormatProperties.html>
- `fn get_physical_device_memory_properties(self: &Self, physical_device: vk::PhysicalDevice) -> vk::PhysicalDeviceMemoryProperties` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceMemoryProperties.html>
- `fn get_physical_device_properties(self: &Self, physical_device: vk::PhysicalDevice) -> vk::PhysicalDeviceProperties` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceProperties.html>
- `fn get_physical_device_queue_family_properties(self: &Self, physical_device: vk::PhysicalDevice) -> Vec<vk::QueueFamilyProperties>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceQueueFamilyProperties.html>
- `fn get_physical_device_features(self: &Self, physical_device: vk::PhysicalDevice) -> vk::PhysicalDeviceFeatures` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceFeatures.html>
- `fn enumerate_physical_devices(self: &Self) -> VkResult<Vec<vk::PhysicalDevice>>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkEnumeratePhysicalDevices.html>
- `fn enumerate_device_extension_properties(self: &Self, device: vk::PhysicalDevice) -> VkResult<Vec<vk::ExtensionProperties>>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkEnumerateDeviceExtensionProperties.html>
- `fn enumerate_device_layer_properties(self: &Self, device: vk::PhysicalDevice) -> VkResult<Vec<vk::LayerProperties>>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkEnumerateDeviceLayerProperties.html>
- `fn get_physical_device_sparse_image_format_properties(self: &Self, physical_device: vk::PhysicalDevice, format: vk::Format, typ: vk::ImageType, samples: vk::SampleCountFlags, usage: vk::ImageUsageFlags, tiling: vk::ImageTiling) -> Vec<vk::SparseImageFormatProperties>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceSparseImageFormatProperties.html>
- `fn load(static_fn: &crate::StaticFn, instance: vk::Instance) -> Self`
- `fn load_with<impl FnMut(&ffi::CStr) -> *const ffi::c_void>(load_fn: impl Trait, instance: vk::Instance) -> Self`
- `fn from_parts_1_3(handle: vk::Instance, instance_fn_1_0: crate::InstanceFnV1_0, instance_fn_1_1: crate::InstanceFnV1_1, instance_fn_1_3: crate::InstanceFnV1_3) -> Self`
- `fn handle(self: &Self) -> vk::Instance`
- `fn fp_v1_1(self: &Self) -> &crate::InstanceFnV1_1`
- `fn enumerate_physical_device_groups_len(self: &Self) -> VkResult<usize>` - Retrieve the number of elements to pass to [`enumerate_physical_device_groups()`][Self::enumerate_physical_device_groups()]
- `fn enumerate_physical_device_groups(self: &Self, out: & mut [vk::PhysicalDeviceGroupProperties]) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkEnumeratePhysicalDeviceGroups.html>
- `fn get_physical_device_features2(self: &Self, physical_device: vk::PhysicalDevice, features: & mut vk::PhysicalDeviceFeatures2)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceFeatures2.html>
- `fn get_physical_device_properties2(self: &Self, physical_device: vk::PhysicalDevice, prop: & mut vk::PhysicalDeviceProperties2)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceProperties2.html>
- `fn get_physical_device_format_properties2(self: &Self, physical_device: vk::PhysicalDevice, format: vk::Format, out: & mut vk::FormatProperties2)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceFormatProperties2.html>
- `fn get_physical_device_image_format_properties2(self: &Self, physical_device: vk::PhysicalDevice, format_info: &vk::PhysicalDeviceImageFormatInfo2, image_format_prop: & mut vk::ImageFormatProperties2) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceImageFormatProperties2.html>
- `fn get_physical_device_queue_family_properties2_len(self: &Self, physical_device: vk::PhysicalDevice) -> usize` - Retrieve the number of elements to pass to [`get_physical_device_queue_family_properties2()`][Self::get_physical_device_queue_family_properties2()]
- `fn get_physical_device_queue_family_properties2(self: &Self, physical_device: vk::PhysicalDevice, out: & mut [vk::QueueFamilyProperties2])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceQueueFamilyProperties2.html>
- `fn get_physical_device_memory_properties2(self: &Self, physical_device: vk::PhysicalDevice, out: & mut vk::PhysicalDeviceMemoryProperties2)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceMemoryProperties2.html>
- `fn get_physical_device_sparse_image_format_properties2_len(self: &Self, physical_device: vk::PhysicalDevice, format_info: &vk::PhysicalDeviceSparseImageFormatInfo2) -> usize` - Retrieve the number of elements to pass to [`get_physical_device_sparse_image_format_properties2()`][Self::get_physical_device_sparse_image_format_properties2()]
- `fn get_physical_device_sparse_image_format_properties2(self: &Self, physical_device: vk::PhysicalDevice, format_info: &vk::PhysicalDeviceSparseImageFormatInfo2, out: & mut [vk::SparseImageFormatProperties2])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceSparseImageFormatProperties2.html>
- `fn get_physical_device_external_buffer_properties(self: &Self, physical_device: vk::PhysicalDevice, external_buffer_info: &vk::PhysicalDeviceExternalBufferInfo, out: & mut vk::ExternalBufferProperties)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceExternalBufferProperties.html>
- `fn get_physical_device_external_fence_properties(self: &Self, physical_device: vk::PhysicalDevice, external_fence_info: &vk::PhysicalDeviceExternalFenceInfo, out: & mut vk::ExternalFenceProperties)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceExternalFenceProperties.html>
- `fn get_physical_device_external_semaphore_properties(self: &Self, physical_device: vk::PhysicalDevice, external_semaphore_info: &vk::PhysicalDeviceExternalSemaphoreInfo, out: & mut vk::ExternalSemaphoreProperties)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceExternalSemaphoreProperties.html>
- `fn fp_v1_3(self: &Self) -> &crate::InstanceFnV1_3`
- `fn get_physical_device_tool_properties_len(self: &Self, physical_device: vk::PhysicalDevice) -> VkResult<usize>` - Retrieve the number of elements to pass to [`get_physical_device_tool_properties()`][Self::get_physical_device_tool_properties()]
- `fn get_physical_device_tool_properties(self: &Self, physical_device: vk::PhysicalDevice, out: & mut [vk::PhysicalDeviceToolProperties]) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceToolProperties.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



