**bevy_render > render_resource > uniform_buffer > UniformBuffer**

# Module: render_resource::uniform_buffer::UniformBuffer

## Contents

**Functions**

- [`write_buffer`](#write_buffer) - Queues writing of data from system RAM to VRAM using the [`RenderDevice`]

---

## bevy_render::render_resource::uniform_buffer::UniformBuffer::write_buffer

*Function*

Queues writing of data from system RAM to VRAM using the [`RenderDevice`]
and the provided [`RenderQueue`], if a GPU-side backing buffer already exists.

If a GPU-side buffer does not already exist for this data, such a buffer is initialized with currently
available data.

```rust
fn write_buffer(self: & mut Self, device: &RenderDevice, queue: &RenderQueue)
```



