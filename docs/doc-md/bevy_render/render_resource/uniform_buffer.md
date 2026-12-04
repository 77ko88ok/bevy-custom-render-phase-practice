**bevy_render > render_resource > uniform_buffer**

# Module: render_resource::uniform_buffer

## Contents

**Structs**

- [`DynamicUniformBuffer`](#dynamicuniformbuffer) - Stores data to be transferred to the GPU and made accessible to shaders as a dynamic uniform buffer.
- [`DynamicUniformBufferWriter`](#dynamicuniformbufferwriter) - A writer that can be used to directly write elements into the target buffer.
- [`UniformBuffer`](#uniformbuffer) - Stores data to be transferred to the GPU and made accessible to shaders as a uniform buffer.

---

## bevy_render::render_resource::uniform_buffer::DynamicUniformBuffer

*Struct*

Stores data to be transferred to the GPU and made accessible to shaders as a dynamic uniform buffer.

Dynamic uniform buffers are available to shaders on a read-only basis. Dynamic uniform buffers are commonly used to make
available to shaders runtime-sized arrays of parameters that are otherwise constant during shader execution, and are best
suited to data that is relatively small in size as they are only guaranteed to support up to 16kB per binding.

The contained data is stored in system RAM. [`write_buffer`](DynamicUniformBuffer::write_buffer) queues
copying of the data from system RAM to VRAM. Data in uniform buffers must follow [std140 alignment/padding requirements],
which is automatically enforced by this structure. Per the WGPU spec, uniform buffers cannot store runtime-sized array
(vectors), or structures with fields that are vectors.

Other options for storing GPU-accessible data are:
* [`BufferVec`](crate::render_resource::BufferVec)
* [`DynamicStorageBuffer`](crate::render_resource::DynamicStorageBuffer)
* [`GpuArrayBuffer`](crate::render_resource::GpuArrayBuffer)
* [`RawBufferVec`](crate::render_resource::RawBufferVec)
* [`StorageBuffer`](crate::render_resource::StorageBuffer)
* [`Texture`](crate::render_resource::Texture)
* [`UniformBuffer`]

[std140 alignment/padding requirements]: https://www.w3.org/TR/WGSL/#address-spaces-uniform

**Generic Parameters:**
- T

**Methods:**

- `fn push(self: & mut Self, value: &T) -> u32` - Push data into the `DynamicUniformBuffer`'s internal vector (residing on system RAM).
- `fn new_with_alignment(alignment: u64) -> Self`
- `fn buffer(self: &Self) -> Option<&Buffer>`
- `fn binding(self: &Self) -> Option<BindingResource>`
- `fn is_empty(self: &Self) -> bool`
- `fn set_label(self: & mut Self, label: Option<&str>)`
- `fn get_label(self: &Self) -> Option<&str>`
- `fn add_usages(self: & mut Self, usage: BufferUsages)` - Add more [`BufferUsages`] to the buffer.
- `fn get_writer<'a>(self: &'a  mut Self, max_count: usize, device: &RenderDevice, queue: &'a RenderQueue) -> Option<DynamicUniformBufferWriter<T>>` - Creates a writer that can be used to directly write elements into the target buffer.
- `fn write_buffer(self: & mut Self, device: &RenderDevice, queue: &RenderQueue)` - Queues writing of data from system RAM to VRAM using the [`RenderDevice`]
- `fn clear(self: & mut Self)`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## bevy_render::render_resource::uniform_buffer::DynamicUniformBufferWriter

*Struct*

A writer that can be used to directly write elements into the target buffer.

For more information, see [`DynamicUniformBuffer::get_writer`].

**Generic Parameters:**
- T

**Methods:**

- `fn write(self: & mut Self, value: &T) -> u32`



## bevy_render::render_resource::uniform_buffer::UniformBuffer

*Struct*

Stores data to be transferred to the GPU and made accessible to shaders as a uniform buffer.

Uniform buffers are available to shaders on a read-only basis. Uniform buffers are commonly used to make available to shaders
parameters that are constant during shader execution, and are best used for data that is relatively small in size as they are
only guaranteed to support up to 16kB per binding.

The contained data is stored in system RAM. [`write_buffer`](UniformBuffer::write_buffer) queues
copying of the data from system RAM to VRAM. Data in uniform buffers must follow [std140 alignment/padding requirements],
which is automatically enforced by this structure. Per the WGPU spec, uniform buffers cannot store runtime-sized array
(vectors), or structures with fields that are vectors.

Other options for storing GPU-accessible data are:
* [`BufferVec`](crate::render_resource::BufferVec)
* [`DynamicStorageBuffer`](crate::render_resource::DynamicStorageBuffer)
* [`DynamicUniformBuffer`]
* [`GpuArrayBuffer`](crate::render_resource::GpuArrayBuffer)
* [`RawBufferVec`](crate::render_resource::RawBufferVec)
* [`StorageBuffer`](crate::render_resource::StorageBuffer)
* [`Texture`](crate::render_resource::Texture)

[std140 alignment/padding requirements]: https://www.w3.org/TR/WGSL/#address-spaces-uniform

**Generic Parameters:**
- T

**Methods:**

- `fn buffer(self: &Self) -> Option<&Buffer>`
- `fn binding(self: &Self) -> Option<BindingResource>`
- `fn set(self: & mut Self, value: T)` - Set the data the buffer stores.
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



