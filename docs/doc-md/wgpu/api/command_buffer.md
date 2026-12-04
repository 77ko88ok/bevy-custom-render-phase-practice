**wgpu > api > command_buffer**

# Module: api::command_buffer

## Contents

**Structs**

- [`CommandBuffer`](#commandbuffer) - Handle to a command buffer on the GPU.

---

## wgpu::api::command_buffer::CommandBuffer

*Struct*

Handle to a command buffer on the GPU.

A `CommandBuffer` represents a complete sequence of commands that may be submitted to a command
queue with [`Queue::submit`]. A `CommandBuffer` is obtained by recording a series of commands to
a [`CommandEncoder`] and then calling [`CommandEncoder::finish`].

Corresponds to [WebGPU `GPUCommandBuffer`](https://gpuweb.github.io/gpuweb/#command-buffer).

**Methods:**

- `fn map_buffer_on_submit<S, impl FnOnce(Result<(), BufferAsyncError>) + WasmNotSend + 'static>(self: &Self, buffer: &api::Buffer, mode: MapMode, bounds: S, callback: impl Trait)` - On submission, maps the buffer to host (CPU) memory, making it available
- `fn on_submitted_work_done<impl FnOnce() + Send + 'static>(self: &Self, callback: impl Trait)` - Registers a callback that is invoked when this command buffer’s work finishes

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



