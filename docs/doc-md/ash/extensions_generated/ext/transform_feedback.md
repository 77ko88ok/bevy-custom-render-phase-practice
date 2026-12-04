**ash > extensions_generated > ext > transform_feedback**

# Module: extensions_generated::ext::transform_feedback

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_transform_feedback device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_transform_feedback device-level function pointers

---

## ash::extensions_generated::ext::transform_feedback::Device

*Struct*

VK_EXT_transform_feedback device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::transform_feedback::DeviceFn

*Struct*

Raw VK_EXT_transform_feedback device-level function pointers

**Fields:**
- `cmd_bind_transform_feedback_buffers_ext: PFN_vkCmdBindTransformFeedbackBuffersEXT`
- `cmd_begin_transform_feedback_ext: PFN_vkCmdBeginTransformFeedbackEXT`
- `cmd_end_transform_feedback_ext: PFN_vkCmdEndTransformFeedbackEXT`
- `cmd_begin_query_indexed_ext: PFN_vkCmdBeginQueryIndexedEXT`
- `cmd_end_query_indexed_ext: PFN_vkCmdEndQueryIndexedEXT`
- `cmd_draw_indirect_byte_count_ext: PFN_vkCmdDrawIndirectByteCountEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



