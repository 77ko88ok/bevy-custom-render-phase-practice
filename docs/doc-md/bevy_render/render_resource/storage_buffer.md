**bevy_render > render_resource > storage_buffer**

# Module: render_resource::storage_buffer

## Contents

**Structs**

- [`DynamicStorageBuffer`](#dynamicstoragebuffer) - Stores data to be transferred to the GPU and made accessible to shaders as a dynamic storage buffer.
- [`StorageBuffer`](#storagebuffer) - Stores data to be transferred to the GPU and made accessible to shaders as a storage buffer.

---

## bevy_render::render_resource::storage_buffer::DynamicStorageBuffer

*Struct*

Stores data to be transferred to the GPU and made accessible to shaders as a dynamic storage buffer.

This is just a [`StorageBuffer`], but also allows you to set dynamic offsets.

Dynamic storage buffers can be made available to shaders in some combination of read/write mode, and can store large amounts
of data. Note however that WebGL2 does not support storage buffers, so consider alternative options in this case. Dynamic
storage buffers support multiple separate bindings at dynamic byte offsets and so have a
[`push`](DynamicStorageBuffer::push) method.

The contained data is stored in system RAM. [`write_buffer`](DynamicStorageBuffer::write_buffer)
queues copying of the data from system RAM to VRAM. The data within a storage buffer binding must conform to
[std430 alignment/padding requirements]. `DynamicStorageBuffer` takes care of serializing the inner type to conform to
these requirements. Each item [`push`](DynamicStorageBuffer::push)ed into this structure
will additionally be aligned to meet dynamic offset alignment requirements.

Other options for storing GPU-accessible data are:
* [`BufferVec`](crate::render_resource::BufferVec)
* [`DynamicUniformBuffer`](crate::render_resource::DynamicUniformBuffer)
* [`GpuArrayBuffer`](crate::render_resource::GpuArrayBuffer)
* [`RawBufferVec`](crate::render_resource::RawBufferVec)
* [`StorageBuffer`]
* [`Texture`](crate::render_resource::Texture)
* [`UniformBuffer`](crate::render_resource::UniformBuffer)

[std430 alignment/padding requirements]: https://www.w3.org/TR/WGSL/#address-spaces-storage

**Generic Parameters:**
- T

**Methods:**

- `fn buffer(self: &Self) -> Option<&Buffer>`
- `fn binding(self: &Self) -> Option<BindingResource>`
- `fn is_empty(self: &Self) -> bool`
- `fn push(self: & mut Self, value: T) -> u32`
- `fn set_label(self: & mut Self, label: Option<&str>)`
- `fn get_label(self: &Self) -> Option<&str>`
- `fn add_usages(self: & mut Self, usage: BufferUsages)` - Add more [`BufferUsages`] to the buffer.
- `fn write_buffer(self: & mut Self, device: &RenderDevice, queue: &RenderQueue)`
- `fn clear(self: & mut Self)`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## bevy_render::render_resource::storage_buffer::StorageBuffer

*Struct*

Stores data to be transferred to the GPU and made accessible to shaders as a storage buffer.

Storage buffers can be made available to shaders in some combination of read/write mode, and can store large amounts of data.
Note however that WebGL2 does not support storage buffers, so consider alternative options in this case.

Storage buffers can store runtime-sized arrays, but only if they are the last field in a structure.

The contained data is stored in system RAM. [`write_buffer`](StorageBuffer::write_buffer) queues
copying of the data from system RAM to VRAM. Storage buffers must conform to [std430 alignment/padding requirements], which
is automatically enforced by this structure.

Other options for storing GPU-accessible data are:
* [`BufferVec`](crate::render_resource::BufferVec)
* [`DynamicStorageBuffer`]
* [`DynamicUniformBuffer`](crate::render_resource::DynamicUniformBuffer)
* [`GpuArrayBuffer`](crate::render_resource::GpuArrayBuffer)
* [`RawBufferVec`](crate::render_resource::RawBufferVec)
* [`Texture`](crate::render_resource::Texture)
* [`UniformBuffer`](crate::render_resource::UniformBuffer)

[std430 alignment/padding requirements]: https://www.w3.org/TR/WGSL/#address-spaces-storage

**Generic Parameters:**
- T

**Methods:**

- `fn buffer(self: &Self) -> Option<&Buffer>`
- `fn binding(self: &Self) -> Option<BindingResource>`
- `fn set(self: & mut Self, value: T)`
- `fn get(self: &Self) -> &T`
- `fn get_mut(self: & mut Self) -> & mut T`
- `fn set_label(self: & mut Self, label: Option<&str>)`
- `fn get_label(self: &Self) -> Option<&str>`
- `fn add_usages(self: & mut Self, usage: BufferUsages)` - Add more [`BufferUsages`] to the buffer.
- `fn write_buffer(self: & mut Self, device: &RenderDevice, queue: &RenderQueue)` - Queues writing of data from system RAM to VRAM using the [`RenderDevice`]

**Trait Implementations:**

- **From**
  - `fn from(value: T) -> Self`
- **Default**
  - `fn default() -> Self`



