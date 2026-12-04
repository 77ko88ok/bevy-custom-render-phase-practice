**ash > extensions_generated > khr > create_renderpass2**

# Module: extensions_generated::khr::create_renderpass2

## Contents

**Structs**

- [`Device`](#device) - VK_KHR_create_renderpass2 device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_KHR_create_renderpass2 device-level function pointers

---

## ash::extensions_generated::khr::create_renderpass2::Device

*Struct*

VK_KHR_create_renderpass2 device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn create_render_pass2(self: &Self, create_info: &vk::RenderPassCreateInfo2, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::RenderPass>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateRenderPass2.html>
- `fn cmd_begin_render_pass2(self: &Self, command_buffer: vk::CommandBuffer, render_pass_begin_info: &vk::RenderPassBeginInfo, subpass_begin_info: &vk::SubpassBeginInfo)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdBeginRenderPass2.html>
- `fn cmd_next_subpass2(self: &Self, command_buffer: vk::CommandBuffer, subpass_begin_info: &vk::SubpassBeginInfo, subpass_end_info: &vk::SubpassEndInfo)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdNextSubpass2.html>
- `fn cmd_end_render_pass2(self: &Self, command_buffer: vk::CommandBuffer, subpass_end_info: &vk::SubpassEndInfo)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdEndRenderPass2.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::khr::create_renderpass2::DeviceFn

*Struct*

Raw VK_KHR_create_renderpass2 device-level function pointers

**Fields:**
- `create_render_pass2_khr: PFN_vkCreateRenderPass2`
- `cmd_begin_render_pass2_khr: PFN_vkCmdBeginRenderPass2`
- `cmd_next_subpass2_khr: PFN_vkCmdNextSubpass2`
- `cmd_end_render_pass2_khr: PFN_vkCmdEndRenderPass2`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



