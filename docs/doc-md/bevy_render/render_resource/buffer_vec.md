**bevy_render > render_resource > buffer_vec**

# Module: render_resource::buffer_vec

## Contents

**Structs**

- [`AtomicRawBufferVec`](#atomicrawbuffervec) - A [`RawBufferVec`] that holds data that implements [`AtomicPod`].
- [`BufferVec`](#buffervec) - Like [`RawBufferVec`], but doesn't require that the data type `T` be
- [`PartialBufferVec`](#partialbuffervec) - A hybrid of [`RawBufferVec`] and [`UninitBufferVec`] that allows the CPU to
- [`RawBufferVec`](#rawbuffervec) - A structure for storing raw bytes that have already been properly formatted
- [`UninitBufferVec`](#uninitbuffervec) - Like a [`BufferVec`], but only reserves space on the GPU for elements

**Enums**

- [`WriteBufferRangeError`](#writebufferrangeerror) - Error returned when `write_buffer_range` fails

---

## bevy_render::render_resource::buffer_vec::AtomicRawBufferVec

*Struct*

A [`RawBufferVec`] that holds data that implements [`AtomicPod`].

This allows multiple threads to update the buffer to be sent to the GPU
simultaneously. Note that they may only update *existing* data; pushing
*new* data still requires exclusive access.

**Generic Parameters:**
- T

**Methods:**

- `fn new(buffer_usage: BufferUsages) -> Self` - Creates a new [`AtomicRawBufferVec`].
- `fn with_label(buffer_usage: BufferUsages, label: &str) -> Self` - Creates a new [`AtomicRawBufferVec`] with a custom label.
- `fn clear(self: & mut Self)` - Removes all elements from the buffer.
- `fn len(self: &Self) -> u32` - Returns the number of elements in the buffer.
- `fn is_empty(self: &Self) -> bool` - Returns true if the vector is empty.
- `fn push(self: & mut Self, value: T) -> u32` - Adds a new value to the buffer, and returns its index.
- `fn get(self: &Self, index: u32) -> T` - Copies a value out of the buffer.
- `fn set(self: &Self, index: u32, value: T)` - Sets the value at the given index.
- `fn reserve(self: & mut Self, capacity: usize, device: &RenderDevice)` - Creates a [`Buffer`] on the [`RenderDevice`] with size
- `fn write_buffer(self: & mut Self, device: &RenderDevice, queue: &RenderQueue)` - Queues writing of data from system RAM to VRAM using the
- `fn write_buffer_range(self: & mut Self, range: Range<usize>, device: &RenderDevice, queue: &RenderQueue)` - Queues writing of data from system RAM to VRAM using the
- `fn buffer(self: &Self) -> Option<&Buffer>` - Returns a handle to the buffer, if the data has been uploaded.
- `fn grow(self: & mut Self, new_len: u32)` - Grows the buffer by adding default values so that it's at least the
- `fn truncate(self: & mut Self, len: u32)` - Truncates the buffer to the given length.



## bevy_render::render_resource::buffer_vec::BufferVec

*Struct*

Like [`RawBufferVec`], but doesn't require that the data type `T` be
[`NoUninit`].

This is a high-performance data structure that you should use whenever
possible if your data is more complex than is suitable for [`RawBufferVec`].
The [`ShaderType`] trait from the `encase` library is used to ensure that
the data is correctly aligned for use by the GPU.

For performance reasons, unlike [`RawBufferVec`], this type doesn't allow
CPU access to the data after it's been added via [`BufferVec::push`]. If you
need CPU access to the data, consider another type, such as
[`StorageBuffer`][super::StorageBuffer].

Other options for storing GPU-accessible data are:
* [`DynamicStorageBuffer`](crate::render_resource::DynamicStorageBuffer)
* [`DynamicUniformBuffer`](crate::render_resource::DynamicUniformBuffer)
* [`GpuArrayBuffer`](crate::render_resource::GpuArrayBuffer)
* [`RawBufferVec`]
* [`StorageBuffer`](crate::render_resource::StorageBuffer)
* [`Texture`](crate::render_resource::Texture)
* [`UniformBuffer`](crate::render_resource::UniformBuffer)

**Generic Parameters:**
- T

**Methods:**

- `fn new(buffer_usage: BufferUsages) -> Self` - Creates a new [`BufferVec`] with the given [`BufferUsages`].
- `fn buffer(self: &Self) -> Option<&Buffer>` - Returns a handle to the buffer, if the data has been uploaded.
- `fn binding(self: &Self) -> Option<BindingResource>` - Returns the binding for the buffer if the data has been uploaded.
- `fn capacity(self: &Self) -> usize` - Returns the amount of space that the GPU will use before reallocating.
- `fn len(self: &Self) -> usize` - Returns the number of items that have been pushed to this buffer.
- `fn is_empty(self: &Self) -> bool` - Returns true if the buffer is empty.
- `fn push(self: & mut Self, value: T) -> usize` - Adds a new value and returns its index.
- `fn set_label(self: & mut Self, label: Option<&str>)` - Changes the debugging label of the buffer.
- `fn get_label(self: &Self) -> Option<&str>` - Returns the label
- `fn reserve_internal(self: & mut Self, count: usize)` - Preallocates space for `count` elements in the internal CPU-side buffer.
- `fn reserve(self: & mut Self, capacity: usize, device: &RenderDevice)` - Creates a [`Buffer`] on the [`RenderDevice`] with size
- `fn write_buffer(self: & mut Self, device: &RenderDevice, queue: &RenderQueue)` - Queues writing of data from system RAM to VRAM using the [`RenderDevice`]
- `fn write_buffer_range(self: & mut Self, render_queue: &RenderQueue, range: Range<usize>) -> Result<(), WriteBufferRangeError>` - Queues writing of data from system RAM to VRAM using the [`RenderDevice`]
- `fn truncate(self: & mut Self, len: usize)` - Reduces the length of the buffer.
- `fn clear(self: & mut Self)` - Removes all elements from the buffer.



## bevy_render::render_resource::buffer_vec::PartialBufferVec

*Struct*

A hybrid of [`RawBufferVec`] and [`UninitBufferVec`] that allows the CPU to
push elements and to leave room for uninitialized elements for the GPU to
populate at the end of the array.

All CPU elements mush be pushed *before* any trailing uninitialized elements
can be reserved. In debug mode, this data structure enforces these
preconditions with assertions.

**Generic Parameters:**
- T

**Methods:**

- `fn new(buffer_usages: BufferUsages, label: String) -> PartialBufferVec<T>` - Creates a new [`PartialBufferVec`] with the given allowed usages and the
- `fn buffer(self: &Self) -> Option<&Buffer>` - Returns the allocated GPU buffer, if one exists.
- `fn clear(self: & mut Self)` - Clears out the buffer, setting both the number of CPU-initialized
- `fn write_buffer(self: & mut Self, render_device: &RenderDevice, render_queue: &RenderQueue)` - Writes the buffer to the GPU.
- `fn is_empty(self: &Self) -> bool` - Returns true if this buffer is empty: i.e. if [`Self::len`] would return
- `fn len(self: &Self) -> usize` - Returns the total number of elements, both initialized and
- `fn push_init(self: & mut Self, value: T) -> usize` - Pushes an element with the given value to the buffer and returns its
- `fn push_multiple_uninit(self: & mut Self, count: usize) -> usize` - Pushes the given number of uninitialized elements to the end of the list
- `fn set(self: & mut Self, index: usize, value: T)` - Sets the value at the given index to the given value.
- `fn push_multiple_init(self: & mut Self, count: usize) -> usize` - Pushes `count` copies of `T::default` to the array.



## bevy_render::render_resource::buffer_vec::RawBufferVec

*Struct*

A structure for storing raw bytes that have already been properly formatted
for use by the GPU.

"Properly formatted" means that item data already meets the alignment and padding
requirements for how it will be used on the GPU. The item type must implement [`NoUninit`]
for its data representation to be directly copyable.

Index, vertex, and instance-rate vertex buffers have no alignment nor padding requirements and
so this helper type is a good choice for them.

The contained data is stored in system RAM. Calling [`reserve`](RawBufferVec::reserve)
allocates VRAM from the [`RenderDevice`].
[`write_buffer`](RawBufferVec::write_buffer) queues copying of the data
from system RAM to VRAM.

Other options for storing GPU-accessible data are:
* [`BufferVec`]
* [`DynamicStorageBuffer`](crate::render_resource::DynamicStorageBuffer)
* [`DynamicUniformBuffer`](crate::render_resource::DynamicUniformBuffer)
* [`GpuArrayBuffer`](crate::render_resource::GpuArrayBuffer)
* [`StorageBuffer`](crate::render_resource::StorageBuffer)
* [`Texture`](crate::render_resource::Texture)
* [`UniformBuffer`](crate::render_resource::UniformBuffer)

**Generic Parameters:**
- T

**Methods:**

- `fn new(buffer_usage: BufferUsages) -> Self` - Creates a new [`RawBufferVec`] with the given [`BufferUsages`].
- `fn buffer(self: &Self) -> Option<&Buffer>` - Returns a handle to the buffer, if the data has been uploaded.
- `fn binding(self: &Self) -> Option<BindingResource>` - Returns the binding for the buffer if the data has been uploaded.
- `fn capacity(self: &Self) -> usize` - Returns the amount of space that the GPU will use before reallocating.
- `fn len(self: &Self) -> usize` - Returns the number of items that have been pushed to this buffer.
- `fn is_empty(self: &Self) -> bool` - Returns true if the buffer is empty.
- `fn push(self: & mut Self, value: T) -> usize` - Adds a new value and returns its index.
- `fn append(self: & mut Self, other: & mut RawBufferVec<T>)`
- `fn get(self: &Self, index: u32) -> Option<&T>` - Returns the value at the given index.
- `fn set(self: & mut Self, index: u32, value: T)` - Sets the value at the given index.
- `fn reserve_internal(self: & mut Self, count: usize)` - Preallocates space for `count` elements in the internal CPU-side buffer.
- `fn set_label(self: & mut Self, label: Option<&str>)` - Changes the debugging label of the buffer.
- `fn get_label(self: &Self) -> Option<&str>` - Returns the label
- `fn reserve(self: & mut Self, capacity: usize, device: &RenderDevice)` - Creates a [`Buffer`] on the [`RenderDevice`] with size
- `fn write_buffer(self: & mut Self, device: &RenderDevice, queue: &RenderQueue)` - Queues writing of data from system RAM to VRAM using the [`RenderDevice`]
- `fn write_buffer_range(self: & mut Self, render_queue: &RenderQueue, range: Range<usize>) -> Result<(), WriteBufferRangeError>` - Queues writing of data from system RAM to VRAM using the [`RenderDevice`]
- `fn truncate(self: & mut Self, len: usize)` - Reduces the length of the buffer.
- `fn clear(self: & mut Self)` - Removes all elements from the buffer.
- `fn pop(self: & mut Self) -> Option<T>` - Removes and returns the last element in the buffer.
- `fn swap_remove(self: & mut Self, index: usize) -> T`
- `fn values(self: &Self) -> &Vec<T>`
- `fn values_mut(self: & mut Self) -> & mut Vec<T>`
- `fn grow_set(self: & mut Self, index: u32, value: T)`

**Trait Implementations:**

- **Extend**
  - `fn extend<I>(self: & mut Self, iter: I)`



## bevy_render::render_resource::buffer_vec::UninitBufferVec

*Struct*

Like a [`BufferVec`], but only reserves space on the GPU for elements
instead of initializing them CPU-side.

This type is useful when you're accumulating "output slots" for a GPU
compute shader to write into.

The type `T` need not be [`NoUninit`], unlike [`RawBufferVec`]; it only has to
be [`GpuArrayBufferable`].

**Generic Parameters:**
- T

**Methods:**

- `fn new(buffer_usage: BufferUsages) -> Self` - Creates a new [`UninitBufferVec`] with the given [`BufferUsages`].
- `fn buffer(self: &Self) -> Option<&Buffer>` - Returns the buffer, if allocated.
- `fn binding(self: &Self) -> Option<BindingResource>` - Returns the binding for the buffer if the data has been uploaded.
- `fn add(self: & mut Self) -> usize` - Reserves space for one more element in the buffer and returns its index.
- `fn add_multiple(self: & mut Self, count: usize) -> usize` - Reserves space for the given number of elements in the buffer and
- `fn is_empty(self: &Self) -> bool` - Returns true if no elements have been added to this [`UninitBufferVec`].
- `fn clear(self: & mut Self)` - Removes all elements from the buffer.
- `fn len(self: &Self) -> usize` - Returns the length of the buffer.
- `fn capacity(self: &Self) -> usize` - Returns the amount of space that the GPU will use before reallocating.
- `fn set_label(self: & mut Self, label: Option<&str>)` - Changes the debugging label of the buffer.
- `fn get_label(self: &Self) -> Option<&str>` - Returns the label
- `fn reserve(self: & mut Self, capacity: usize, device: &RenderDevice)` - Materializes the buffer on the GPU with space for `capacity` elements.
- `fn write_buffer(self: & mut Self, device: &RenderDevice)` - Materializes the buffer on the GPU, with an appropriate size for the



## bevy_render::render_resource::buffer_vec::WriteBufferRangeError

*Enum*

Error returned when `write_buffer_range` fails

See [`RawBufferVec::write_buffer_range`] [`BufferVec::write_buffer_range`]

**Variants:**
- `RangeBiggerThanBuffer`
- `BufferNotInitialized`
- `NoValuesToUpload`

**Traits:** Eq, Copy, Error

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



