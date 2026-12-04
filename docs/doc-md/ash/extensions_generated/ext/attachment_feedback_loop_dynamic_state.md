**ash > extensions_generated > ext > attachment_feedback_loop_dynamic_state**

# Module: extensions_generated::ext::attachment_feedback_loop_dynamic_state

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_attachment_feedback_loop_dynamic_state device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_attachment_feedback_loop_dynamic_state device-level function pointers

---

## ash::extensions_generated::ext::attachment_feedback_loop_dynamic_state::Device

*Struct*

VK_EXT_attachment_feedback_loop_dynamic_state device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::attachment_feedback_loop_dynamic_state::DeviceFn

*Struct*

Raw VK_EXT_attachment_feedback_loop_dynamic_state device-level function pointers

**Fields:**
- `cmd_set_attachment_feedback_loop_enable_ext: PFN_vkCmdSetAttachmentFeedbackLoopEnableEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



