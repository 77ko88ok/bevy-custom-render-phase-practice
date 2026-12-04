**ash > extensions_generated > khr > maintenance6**

# Module: extensions_generated::khr::maintenance6

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_maintenance6 device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_maintenance6 device-level function pointers

---

## ash::extensions_generated::khr::maintenance6::Device

*Struct*

VK_KHR_maintenance6 device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn cmd_bind_descriptor_sets2(self: &Self, command_buffer: vk::CommandBuffer, bind_descriptor_sets_info: &vk::BindDescriptorSetsInfoKHR)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdBindDescriptorSets2KHR.html>
- `fn cmd_push_constants2(self: &Self, command_buffer: vk::CommandBuffer, push_constants_info: &vk::PushConstantsInfoKHR)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdPushConstants2KHR.html>
- `fn cmd_push_descriptor_set2(self: &Self, command_buffer: vk::CommandBuffer, push_descriptor_set_info: &vk::PushDescriptorSetInfoKHR)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdPushDescriptorSet2KHR.html>
- `fn cmd_push_descriptor_set_with_template2(self: &Self, command_buffer: vk::CommandBuffer, push_descriptor_set_with_template_info: &vk::PushDescriptorSetWithTemplateInfoKHR)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdPushDescriptorSetWithTemplate2KHR.html>
- `fn cmd_set_descriptor_buffer_offsets2(self: &Self, command_buffer: vk::CommandBuffer, set_descriptor_buffer_offsets_info: &vk::SetDescriptorBufferOffsetsInfoEXT)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetDescriptorBufferOffsets2EXT.html>
- `fn cmd_bind_descriptor_buffer_embedded_samplers2(self: &Self, command_buffer: vk::CommandBuffer, bind_descriptor_buffer_embedded_samplers_info: &vk::BindDescriptorBufferEmbeddedSamplersInfoEXT)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdBindDescriptorBufferEmbeddedSamplers2EXT.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::maintenance6::DeviceFn

*Struct*

Raw VK_KHR_maintenance6 device-level function pointers

**Fields:**
- `cmd_bind_descriptor_sets2_khr: PFN_vkCmdBindDescriptorSets2KHR`
- `cmd_push_constants2_khr: PFN_vkCmdPushConstants2KHR`
- `cmd_push_descriptor_set2_khr: PFN_vkCmdPushDescriptorSet2KHR`
- `cmd_push_descriptor_set_with_template2_khr: PFN_vkCmdPushDescriptorSetWithTemplate2KHR`
- `cmd_set_descriptor_buffer_offsets2_ext: PFN_vkCmdSetDescriptorBufferOffsets2EXT`
- `cmd_bind_descriptor_buffer_embedded_samplers2_ext: PFN_vkCmdBindDescriptorBufferEmbeddedSamplers2EXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



