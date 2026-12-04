**ash > extensions_generated > nv > device_diagnostic_checkpoints**

# Module: extensions_generated::nv::device_diagnostic_checkpoints

## Contents

**Structs**

- [`Device`](#device) - VK_NV_device_diagnostic_checkpoints device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_NV_device_diagnostic_checkpoints device-level function pointers

---

## ash::extensions_generated::nv::device_diagnostic_checkpoints::Device

*Struct*

VK_NV_device_diagnostic_checkpoints device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn cmd_set_checkpoint(self: &Self, command_buffer: vk::CommandBuffer, p_checkpoint_marker: *const ffi::c_void)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdSetCheckpointNV.html>
- `fn get_queue_checkpoint_data_len(self: &Self, queue: vk::Queue) -> usize` - Retrieve the number of elements to pass to [`get_queue_checkpoint_data()`][Self::get_queue_checkpoint_data()]
- `fn get_queue_checkpoint_data(self: &Self, queue: vk::Queue, out: & mut [vk::CheckpointDataNV])` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetQueueCheckpointDataNV.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::nv::device_diagnostic_checkpoints::DeviceFn

*Struct*

Raw VK_NV_device_diagnostic_checkpoints device-level function pointers

**Fields:**
- `cmd_set_checkpoint_nv: PFN_vkCmdSetCheckpointNV`
- `get_queue_checkpoint_data_nv: PFN_vkGetQueueCheckpointDataNV`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



