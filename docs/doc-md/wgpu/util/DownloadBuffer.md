**wgpu > util > DownloadBuffer**

# Module: util::DownloadBuffer

## Contents

**Functions**

- [`read_buffer`](#read_buffer) - Asynchronously read the contents of a buffer by copying it to a staging buffer.

---

## wgpu::util::DownloadBuffer::read_buffer

*Function*

Asynchronously read the contents of a buffer by copying it to a staging buffer.

`buffer_slice`’s buffer must have been created with [`BufferUsages::COPY_SRC`].
The slice’s size must be a multiple of 4.

`callback` will be called when the data is available.
If you are not submitting further work, you must call
[`Device::poll()`][crate::Device::poll] repeatedly until the callback completes.

```rust
fn read_buffer<impl FnOnce(Result<Self, super::BufferAsyncError>) + Send + 'static>(device: &super::Device, queue: &super::Queue, buffer_slice: &super::BufferSlice, callback: impl Trait)
```



