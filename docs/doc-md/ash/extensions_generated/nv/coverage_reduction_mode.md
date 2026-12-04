**ash > extensions_generated > nv > coverage_reduction_mode**

# Module: extensions_generated::nv::coverage_reduction_mode

## Contents

**Structs**

- [`Instance`](#instance) - VK_NV_coverage_reduction_mode instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_NV_coverage_reduction_mode instance-level function pointers

---

## ash::extensions_generated::nv::coverage_reduction_mode::Instance

*Struct*

VK_NV_coverage_reduction_mode instance-level functions

**Methods:**

- `fn get_physical_device_supported_framebuffer_mixed_samples_combinations_len(self: &Self, physical_device: vk::PhysicalDevice) -> VkResult<usize>` - Retrieve the number of elements to pass to [`get_physical_device_supported_framebuffer_mixed_samples_combinations()`][Self::get_physical_device_supported_framebuffer_mixed_samples_combinations()]
- `fn get_physical_device_supported_framebuffer_mixed_samples_combinations(self: &Self, physical_device: vk::PhysicalDevice, out: & mut [vk::FramebufferMixedSamplesCombinationNV]) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPhysicalDeviceSupportedFramebufferMixedSamplesCombinationsNV.html>
- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::nv::coverage_reduction_mode::InstanceFn

*Struct*

Raw VK_NV_coverage_reduction_mode instance-level function pointers

**Fields:**
- `get_physical_device_supported_framebuffer_mixed_samples_combinations_nv: PFN_vkGetPhysicalDeviceSupportedFramebufferMixedSamplesCombinationsNV`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



