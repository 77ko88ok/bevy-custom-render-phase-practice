**ash > extensions_generated > ext > descriptor_buffer**

# Module: extensions_generated::ext::descriptor_buffer

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_descriptor_buffer device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_descriptor_buffer device-level function pointers

---

## ash::extensions_generated::ext::descriptor_buffer::Device

*Struct*

VK_EXT_descriptor_buffer device-level functions

**Methods:**

- `fn get_descriptor_set_layout_size(self: &Self, layout: vk::DescriptorSetLayout) -> vk::DeviceSize` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDescriptorSetLayoutSizeEXT.html>
- `fn get_descriptor_set_layout_binding_offset(self: &Self, layout: vk::DescriptorSetLayout, binding: u32) -> vk::DeviceSize` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDescriptorSetLayoutBindingOffsetEXT.html>
- `fn get_descriptor(self: &Self, descriptor_info: &vk::DescriptorGetInfoEXT, descriptor: & mut [u8])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetDescriptorEXT.html>
- `fn cmd_bind_descriptor_buffers(self: &Self, command_buffer: vk::CommandBuffer, binding_info: &[vk::DescriptorBufferBindingInfoEXT])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdBindDescriptorBuffersEXT.html>
- `fn cmd_set_descriptor_buffer_offsets(self: &Self, command_buffer: vk::CommandBuffer, pipeline_bind_point: vk::PipelineBindPoint, layout: vk::PipelineLayout, first_set: u32, buffer_indices: &[u32], offsets: &[vk::DeviceSize])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetDescriptorBufferOffsetsEXT.html>
- `fn cmd_bind_descriptor_buffer_embedded_samplers(self: &Self, command_buffer: vk::CommandBuffer, pipeline_bind_point: vk::PipelineBindPoint, layout: vk::PipelineLayout, set: u32)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdBindDescriptorBufferEmbeddedSamplersEXT.html>
- `fn get_buffer_opaque_capture_descriptor_data(self: &Self, info: &vk::BufferCaptureDescriptorDataInfoEXT, data: & mut [u8]) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetBufferOpaqueCaptureDescriptorDataEXT.html>
- `fn get_image_opaque_capture_descriptor_data(self: &Self, info: &vk::ImageCaptureDescriptorDataInfoEXT, data: & mut [u8]) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetImageOpaqueCaptureDescriptorDataEXT.html>
- `fn get_image_view_opaque_capture_descriptor_data(self: &Self, info: &vk::ImageViewCaptureDescriptorDataInfoEXT, data: & mut [u8]) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetImageViewOpaqueCaptureDescriptorDataEXT.html>
- `fn get_sampler_opaque_capture_descriptor_data(self: &Self, info: &vk::SamplerCaptureDescriptorDataInfoEXT, data: & mut [u8]) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetSamplerOpaqueCaptureDescriptorDataEXT.html>
- `fn get_acceleration_structure_opaque_capture_descriptor_data(self: &Self, info: &vk::AccelerationStructureCaptureDescriptorDataInfoEXT, data: & mut [u8]) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetAccelerationStructureOpaqueCaptureDescriptorDataEXT.html>
- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::descriptor_buffer::DeviceFn

*Struct*

Raw VK_EXT_descriptor_buffer device-level function pointers

**Fields:**
- `get_descriptor_set_layout_size_ext: PFN_vkGetDescriptorSetLayoutSizeEXT`
- `get_descriptor_set_layout_binding_offset_ext: PFN_vkGetDescriptorSetLayoutBindingOffsetEXT`
- `get_descriptor_ext: PFN_vkGetDescriptorEXT`
- `cmd_bind_descriptor_buffers_ext: PFN_vkCmdBindDescriptorBuffersEXT`
- `cmd_set_descriptor_buffer_offsets_ext: PFN_vkCmdSetDescriptorBufferOffsetsEXT`
- `cmd_bind_descriptor_buffer_embedded_samplers_ext: PFN_vkCmdBindDescriptorBufferEmbeddedSamplersEXT`
- `get_buffer_opaque_capture_descriptor_data_ext: PFN_vkGetBufferOpaqueCaptureDescriptorDataEXT`
- `get_image_opaque_capture_descriptor_data_ext: PFN_vkGetImageOpaqueCaptureDescriptorDataEXT`
- `get_image_view_opaque_capture_descriptor_data_ext: PFN_vkGetImageViewOpaqueCaptureDescriptorDataEXT`
- `get_sampler_opaque_capture_descriptor_data_ext: PFN_vkGetSamplerOpaqueCaptureDescriptorDataEXT`
- `get_acceleration_structure_opaque_capture_descriptor_data_ext: PFN_vkGetAccelerationStructureOpaqueCaptureDescriptorDataEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



