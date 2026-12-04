**bevy_render > render_resource > storage_buffer > StorageBuffer**

# Module: render_resource::storage_buffer::StorageBuffer

## Contents

**Functions**

- [`write_buffer`](#write_buffer) - Queues writing of data from system RAM to VRAM using the [`RenderDevice`]

---

## bevy_render::render_resource::storage_buffer::StorageBuffer::write_buffer

*Function*

Queues writing of data from system RAM to VRAM using the [`RenderDevice`]
and the provided [`RenderQueue`].

If there is no GPU-side buffer allocated to hold the data currently stored, or if a GPU-side buffer previously
allocated does not have enough capacity, a new GPU-side buffer is created.

```rust
fn write_buffer(self: & mut Self, device: &RenderDevice, queue: &RenderQueue)
```



