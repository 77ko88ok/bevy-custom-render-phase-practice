**ash > extensions_generated > nv > device_diagnostic_checkpoints > Device**

# Module: extensions_generated::nv::device_diagnostic_checkpoints::Device

## Contents

**Functions**

- [`get_queue_checkpoint_data`](#get_queue_checkpoint_data) - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetQueueCheckpointDataNV.html>
- [`get_queue_checkpoint_data_len`](#get_queue_checkpoint_data_len) - Retrieve the number of elements to pass to [`get_queue_checkpoint_data()`][Self::get_queue_checkpoint_data()]

---

## ash::extensions_generated::nv::device_diagnostic_checkpoints::Device::get_queue_checkpoint_data

*Function*

<https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetQueueCheckpointDataNV.html>

Call [`get_queue_checkpoint_data_len()`][Self::get_queue_checkpoint_data_len()] to query the number of elements to pass to `out`.
Be sure to [`Default::default()`]-initialize these elements and optionally set their `p_next` pointer.

```rust
fn get_queue_checkpoint_data(self: &Self, queue: vk::Queue, out: & mut [vk::CheckpointDataNV])
```



## ash::extensions_generated::nv::device_diagnostic_checkpoints::Device::get_queue_checkpoint_data_len

*Function*

Retrieve the number of elements to pass to [`get_queue_checkpoint_data()`][Self::get_queue_checkpoint_data()]

```rust
fn get_queue_checkpoint_data_len(self: &Self, queue: vk::Queue) -> usize
```



