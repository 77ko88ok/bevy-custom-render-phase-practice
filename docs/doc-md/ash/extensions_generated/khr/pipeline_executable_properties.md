**ash > extensions_generated > khr > pipeline_executable_properties**

# Module: extensions_generated::khr::pipeline_executable_properties

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_pipeline_executable_properties device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_pipeline_executable_properties device-level function pointers

---

## ash::extensions_generated::khr::pipeline_executable_properties::Device

*Struct*

VK_KHR_pipeline_executable_properties device-level functions

**Methods:**

- `fn get_pipeline_executable_internal_representations(self: &Self, executable_info: &vk::PipelineExecutableInfoKHR) -> VkResult<Vec<vk::PipelineExecutableInternalRepresentationKHR>>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPipelineExecutableInternalRepresentationsKHR.html>
- `fn get_pipeline_executable_properties(self: &Self, pipeline_info: &vk::PipelineInfoKHR) -> VkResult<Vec<vk::PipelineExecutablePropertiesKHR>>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPipelineExecutablePropertiesKHR.html>
- `fn get_pipeline_executable_statistics(self: &Self, executable_info: &vk::PipelineExecutableInfoKHR) -> VkResult<Vec<vk::PipelineExecutableStatisticKHR>>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPipelineExecutableStatisticsKHR.html>
- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::pipeline_executable_properties::DeviceFn

*Struct*

Raw VK_KHR_pipeline_executable_properties device-level function pointers

**Fields:**
- `get_pipeline_executable_properties_khr: PFN_vkGetPipelineExecutablePropertiesKHR`
- `get_pipeline_executable_statistics_khr: PFN_vkGetPipelineExecutableStatisticsKHR`
- `get_pipeline_executable_internal_representations_khr: PFN_vkGetPipelineExecutableInternalRepresentationsKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



