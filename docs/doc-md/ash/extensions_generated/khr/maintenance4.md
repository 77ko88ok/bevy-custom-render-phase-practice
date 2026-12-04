**ash > extensions_generated > khr > maintenance4**

# Module: extensions_generated::khr::maintenance4

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_maintenance4 device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_maintenance4 device-level function pointers

---

## ash::extensions_generated::khr::maintenance4::Device

*Struct*

VK_KHR_maintenance4 device-level functions

**Methods:**

- `fn get_device_buffer_memory_requirements(self: &Self, memory_requirements: &vk::DeviceBufferMemoryRequirementsKHR, out: & mut vk::MemoryRequirements2)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDeviceBufferMemoryRequirementsKHR.html>
- `fn get_device_image_memory_requirements(self: &Self, memory_requirements: &vk::DeviceImageMemoryRequirementsKHR, out: & mut vk::MemoryRequirements2)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDeviceImageMemoryRequirementsKHR.html>
- `fn get_device_image_sparse_memory_requirements_len(self: &Self, memory_requirements: &vk::DeviceImageMemoryRequirementsKHR) -> usize` - Retrieve the number of elements to pass to [`get_device_image_sparse_memory_requirements()`][Self::get_device_image_sparse_memory_requirements()]
- `fn get_device_image_sparse_memory_requirements(self: &Self, memory_requirements: &vk::DeviceImageMemoryRequirementsKHR, out: & mut [vk::SparseImageMemoryRequirements2])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDeviceImageSparseMemoryRequirementsKHR.html>
- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::maintenance4::DeviceFn

*Struct*

Raw VK_KHR_maintenance4 device-level function pointers

**Fields:**
- `get_device_buffer_memory_requirements_khr: PFN_vkGetDeviceBufferMemoryRequirements`
- `get_device_image_memory_requirements_khr: PFN_vkGetDeviceImageMemoryRequirements`
- `get_device_image_sparse_memory_requirements_khr: PFN_vkGetDeviceImageSparseMemoryRequirements`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



