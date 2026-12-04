**ash > extensions_generated > khr > get_memory_requirements2**

# Module: extensions_generated::khr::get_memory_requirements2

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_get_memory_requirements2 device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_get_memory_requirements2 device-level function pointers

---

## ash::extensions_generated::khr::get_memory_requirements2::Device

*Struct*

VK_KHR_get_memory_requirements2 device-level functions

**Methods:**

- `fn get_buffer_memory_requirements2(self: &Self, info: &vk::BufferMemoryRequirementsInfo2KHR, memory_requirements: & mut vk::MemoryRequirements2KHR)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetBufferMemoryRequirements2KHR.html>
- `fn get_image_memory_requirements2(self: &Self, info: &vk::ImageMemoryRequirementsInfo2KHR, memory_requirements: & mut vk::MemoryRequirements2KHR)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetImageMemoryRequirements2KHR.html>
- `fn get_image_sparse_memory_requirements2_len(self: &Self, info: &vk::ImageSparseMemoryRequirementsInfo2KHR) -> usize` - Retrieve the number of elements to pass to [`get_image_sparse_memory_requirements2()`][Self::get_image_sparse_memory_requirements2()]
- `fn get_image_sparse_memory_requirements2(self: &Self, info: &vk::ImageSparseMemoryRequirementsInfo2KHR, out: & mut [vk::SparseImageMemoryRequirements2KHR])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetImageSparseMemoryRequirements2KHR.html>
- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::get_memory_requirements2::DeviceFn

*Struct*

Raw VK_KHR_get_memory_requirements2 device-level function pointers

**Fields:**
- `get_image_memory_requirements2_khr: PFN_vkGetImageMemoryRequirements2`
- `get_buffer_memory_requirements2_khr: PFN_vkGetBufferMemoryRequirements2`
- `get_image_sparse_memory_requirements2_khr: PFN_vkGetImageSparseMemoryRequirements2`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



