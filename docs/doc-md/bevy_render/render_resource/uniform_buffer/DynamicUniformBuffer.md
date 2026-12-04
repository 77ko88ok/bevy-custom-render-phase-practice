**bevy_render > render_resource > uniform_buffer > DynamicUniformBuffer**

# Module: render_resource::uniform_buffer::DynamicUniformBuffer

## Contents

**Functions**

- [`get_writer`](#get_writer) - Creates a writer that can be used to directly write elements into the target buffer.
- [`push`](#push) - Push data into the `DynamicUniformBuffer`'s internal vector (residing on system RAM).
- [`write_buffer`](#write_buffer) - Queues writing of data from system RAM to VRAM using the [`RenderDevice`]

---

## bevy_render::render_resource::uniform_buffer::DynamicUniformBuffer::get_writer

*Function*

Creates a writer that can be used to directly write elements into the target buffer.

This method uses less memory and performs fewer memory copies using over [`push`] and [`write_buffer`].

`max_count` *must* be greater than or equal to the number of elements that are to be written to the buffer, or
the writer will panic while writing.  Dropping the writer will schedule the buffer write into the provided
[`RenderQueue`].

If there is no GPU-side buffer allocated to hold the data currently stored, or if a GPU-side buffer previously
allocated does not have enough capacity to hold `max_count` elements, a new GPU-side buffer is created.

Returns `None` if there is no allocated GPU-side buffer, and `max_count` is 0.

[`push`]: Self::push
[`write_buffer`]: Self::write_buffer

```rust
fn get_writer<'a>(self: &'a  mut Self, max_count: usize, device: &RenderDevice, queue: &'a RenderQueue) -> Option<DynamicUniformBufferWriter<T>>
```



## bevy_render::render_resource::uniform_buffer::DynamicUniformBuffer::push

*Function*

Push data into the `DynamicUniformBuffer`'s internal vector (residing on system RAM).

```rust
fn push(self: & mut Self, value: &T) -> u32
```



## bevy_render::render_resource::uniform_buffer::DynamicUniformBuffer::write_buffer

*Function*

Queues writing of data from system RAM to VRAM using the [`RenderDevice`]
and the provided [`RenderQueue`].

If there is no GPU-side buffer allocated to hold the data currently stored, or if a GPU-side buffer previously
allocated does not have enough capacity, a new GPU-side buffer is created.

```rust
fn write_buffer(self: & mut Self, device: &RenderDevice, queue: &RenderQueue)
```



