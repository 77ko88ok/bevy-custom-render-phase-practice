**bevy_render > render_resource > buffer_vec > UninitBufferVec**

# Module: render_resource::buffer_vec::UninitBufferVec

## Contents

**Functions**

- [`reserve`](#reserve) - Materializes the buffer on the GPU with space for `capacity` elements.

---

## bevy_render::render_resource::buffer_vec::UninitBufferVec::reserve

*Function*

Materializes the buffer on the GPU with space for `capacity` elements.

If the buffer is already big enough, this function doesn't reallocate
the buffer.

```rust
fn reserve(self: & mut Self, capacity: usize, device: &RenderDevice)
```



