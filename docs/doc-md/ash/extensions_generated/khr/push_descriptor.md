**ash > extensions_generated > khr > push_descriptor**

# Module: extensions_generated::khr::push_descriptor

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_push_descriptor device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_push_descriptor device-level function pointers

---

## ash::extensions_generated::khr::push_descriptor::Device

*Struct*

VK_KHR_push_descriptor device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn cmd_push_descriptor_set(self: &Self, command_buffer: vk::CommandBuffer, pipeline_bind_point: vk::PipelineBindPoint, layout: vk::PipelineLayout, set: u32, descriptor_writes: &[vk::WriteDescriptorSet])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdPushDescriptorSetKHR.html>
- `fn cmd_push_descriptor_set_with_template(self: &Self, command_buffer: vk::CommandBuffer, descriptor_update_template: vk::DescriptorUpdateTemplate, layout: vk::PipelineLayout, set: u32, p_data: *const ffi::c_void)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdPushDescriptorSetWithTemplateKHR.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::push_descriptor::DeviceFn

*Struct*

Raw VK_KHR_push_descriptor device-level function pointers

**Fields:**
- `cmd_push_descriptor_set_khr: PFN_vkCmdPushDescriptorSetKHR`
- `cmd_push_descriptor_set_with_template_khr: PFN_vkCmdPushDescriptorSetWithTemplateKHR`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



