**ash > extensions_generated > ext > pipeline_properties**

# Module: extensions_generated::ext::pipeline_properties

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_pipeline_properties device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_pipeline_properties device-level function pointers

**Traits**

- [`GetPipelinePropertiesEXTParamPipelineProperties`](#getpipelinepropertiesextparampipelineproperties) - Implemented for all types that can be passed as argument to `pipeline_properties` in [`PFN_vkGetPipelinePropertiesEXT`]

---

## ash::extensions_generated::ext::pipeline_properties::Device

*Struct*

VK_EXT_pipeline_properties device-level functions

**Methods:**

- `fn get_pipeline_properties<impl crate::ext::pipeline_properties::GetPipelinePropertiesEXTParamPipelineProperties>(self: &Self, pipeline_info: &vk::PipelineInfoEXT, pipeline_properties: & mut impl Trait) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetPipelinePropertiesEXT.html>
- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::pipeline_properties::DeviceFn

*Struct*

Raw VK_EXT_pipeline_properties device-level function pointers

**Fields:**
- `get_pipeline_properties_ext: PFN_vkGetPipelinePropertiesEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::pipeline_properties::GetPipelinePropertiesEXTParamPipelineProperties

*Trait*

Implemented for all types that can be passed as argument to `pipeline_properties` in [`PFN_vkGetPipelinePropertiesEXT`]



