**wgpu > api > buffer**

# Module: api::buffer

## Contents

**Structs**

- [`Buffer`](#buffer) - Handle to a GPU-accessible buffer.
- [`BufferAsyncError`](#bufferasyncerror) - Error occurred when trying to async map a buffer.
- [`BufferSlice`](#bufferslice) - A slice of a [`Buffer`], to be mapped, used for vertex or index data, or the like.
- [`BufferView`](#bufferview) - A read-only view of a mapped buffer's bytes.
- [`BufferViewMut`](#bufferviewmut) - A write-only view of a mapped buffer's bytes.
- [`MapRangeError`](#maprangeerror) - Error returned by [`BufferSlice::get_mapped_range`] and [`BufferSlice::get_mapped_range_mut`].

**Enums**

- [`MapMode`](#mapmode) - Type of buffer mapping.

**Type Aliases**

- [`BufferDescriptor`](#bufferdescriptor) - Describes a [`Buffer`].

---

## wgpu::api::buffer::Buffer

*Struct*

Handle to a GPU-accessible buffer.

A `Buffer` is a memory allocation for use by the GPU, somewhat analogous to
<code>[Box]&lt;[\[u8\]][primitive@slice]&gt;</code> in Rust.
The contents of buffers are untyped bytes; it is up to the application to
specify the interpretation of the bytes when the buffer is used, in ways
such as [`VertexBufferLayout`].
A single buffer can be used to hold multiple independent pieces of data at
different offsets (e.g. both vertices and indices for one or more meshes).

A `Buffer`'s bytes have "interior mutability": functions like
[`Queue::write_buffer`] or [mapping] a buffer for writing only require a
`&Buffer`, not a `&mut Buffer`, even though they modify its contents. `wgpu`
prevents simultaneous reads and writes of buffer contents using run-time
checks.

Created with [`Device::create_buffer()`] or
[`DeviceExt::create_buffer_init()`].

Corresponds to [WebGPU `GPUBuffer`](https://gpuweb.github.io/gpuweb/#buffer-interface).

[mapping]: Buffer#mapping-buffers

# How to get your data into a buffer

Every `Buffer` starts with all bytes zeroed.
There are many ways to load data into a `Buffer`:

- When creating a buffer, you may set the [`mapped_at_creation`][mac] flag,
  then write to its [`get_mapped_range_mut()`][Buffer::get_mapped_range_mut].
  This only works when the buffer is created and has not yet been used by
  the GPU, but it is all you need for buffers whose contents do not change
  after creation.
  - You may use [`DeviceExt::create_buffer_init()`] as a convenient way to
    do that and copy data from a `&[u8]` you provide.
- After creation, you may use [`Buffer::map_async()`] to map it again;
  however, you then need to wait until the GPU is no longer using the buffer
  before you begin writing.
- You may use [`CommandEncoder::copy_buffer_to_buffer()`] to copy data into
  this buffer from another buffer.
- You may use [`Queue::write_buffer()`] to copy data into the buffer from a
  `&[u8]`. This uses a temporary “staging” buffer managed by `wgpu` to hold
  the data.
  - [`Queue::write_buffer_with()`] allows you to write directly into temporary
    storage instead of providing a slice you already prepared, which may
    allow *your* code to save the allocation of a [`Vec`] or such.
- You may use [`util::StagingBelt`] to manage a set of temporary buffers.
  This may be more efficient than [`Queue::write_buffer_with()`] when you
  have many small copies to perform, but requires more steps to use, and
  tuning of the belt buffer size.
- You may write your own staging buffer management customized to your
  application, based on mapped buffers and
  [`CommandEncoder::copy_buffer_to_buffer()`].
- A GPU computation’s results can be stored in a buffer:
  - A [compute shader][ComputePipeline] may write to a buffer bound as a
    [storage buffer][BufferBindingType::Storage].
  - A render pass may render to a texture which is then copied to a buffer
    using [`CommandEncoder::copy_texture_to_buffer()`].

# Mapping buffers

If a `Buffer` is created with the appropriate [`usage`], it can be *mapped*:
you can make its contents accessible to the CPU as an ordinary `&[u8]` or
`&mut [u8]` slice of bytes. Buffers created with the
[`mapped_at_creation`][mac] flag set are also mapped initially.

Depending on the hardware, the buffer could be memory shared between CPU and
GPU, so that the CPU has direct access to the same bytes the GPU will
consult; or it may be ordinary CPU memory, whose contents the system must
copy to/from the GPU as needed. This crate's API is designed to work the
same way in either case: at any given time, a buffer is either mapped and
available to the CPU, or unmapped and ready for use by the GPU, but never
both. This makes it impossible for either side to observe changes by the
other immediately, and any necessary transfers can be carried out when the
buffer transitions from one state to the other.

There are two ways to map a buffer:

- If [`BufferDescriptor::mapped_at_creation`] is `true`, then the entire
  buffer is mapped when it is created. This is the easiest way to initialize
  a new buffer. You can set `mapped_at_creation` on any kind of buffer,
  regardless of its [`usage`] flags.

- If the buffer's [`usage`] includes the [`MAP_READ`] or [`MAP_WRITE`]
  flags, then you can call `buffer.slice(range).map_async(mode, callback)`
  to map the portion of `buffer` given by `range`. This waits for the GPU to
  finish using the buffer, and invokes `callback` as soon as the buffer is
  safe for the CPU to access.

Once a buffer is mapped:

- You can call `buffer.slice(range).get_mapped_range()` to obtain a
  [`BufferView`], which dereferences to a `&[u8]` that you can use to read
  the buffer's contents.

- Or, you can call `buffer.slice(range).get_mapped_range_mut()` to obtain a
  [`BufferViewMut`], which dereferences to a `&mut [u8]` that you can use to
  read and write the buffer's contents.

The given `range` must fall within the mapped portion of the buffer. If you
attempt to access overlapping ranges, even for shared access only, these
methods panic.

While a buffer is mapped, you may not submit any commands to the GPU that
access it. You may record command buffers that use the buffer, but if you
submit them while the buffer is mapped, submission will panic.

When you are done using the buffer on the CPU, you must call
[`Buffer::unmap`] to make it available for use by the GPU again. All
[`BufferView`] and [`BufferViewMut`] views referring to the buffer must be
dropped before you unmap it; otherwise, [`Buffer::unmap`] will panic.

# Example

If `buffer` was created with [`BufferUsages::MAP_WRITE`], we could fill it
with `f32` values like this:

```
# #[cfg(feature = "noop")]
# let (device, _queue) = wgpu::Device::noop(&wgpu::DeviceDescriptor::default());
# #[cfg(not(feature = "noop"))]
# let device: wgpu::Device = { return; };
#
# let buffer = device.create_buffer(&wgpu::BufferDescriptor {
#     label: None,
#     size: 400,
#     usage: wgpu::BufferUsages::MAP_WRITE,
#     mapped_at_creation: false,
# });
let capturable = buffer.clone();
buffer.map_async(wgpu::MapMode::Write, .., move |result| {
    if result.is_ok() {
        let mut view = capturable.get_mapped_range_mut(..).unwrap();
        let mut floats: wgpu::WriteOnly<[[u8; 4]]> = view.slice(..).into_chunks::<4>().0;
        floats.fill(42.0f32.to_ne_bytes());
        drop(view);
        capturable.unmap();
    }
});
```

This code takes the following steps:

- First, it makes a cloned handle to the buffer for capture by
  the callback passed to [`map_async`]. Since a [`map_async`] callback may be
  invoked from another thread, interaction between the callback and the
  thread calling [`map_async`] generally requires some sort of shared heap
  data like this. In real code, there might be an [`Arc`] to some larger
  structure that itself owns `buffer`.

- Then, it calls [`Buffer::slice`] to make a [`BufferSlice`] referring to
  the buffer's entire contents.

- Next, it calls [`BufferSlice::map_async`] to request that the bytes to
  which the slice refers be made accessible to the CPU ("mapped"). This may
  entail waiting for previously enqueued operations on `buffer` to finish.
  Although [`map_async`] itself always returns immediately, it saves the
  callback function to be invoked later.

- When some later call to [`Device::poll`] or [`Instance::poll_all`] (not
  shown in this example) determines that the buffer is mapped and ready for
  the CPU to use, it invokes the callback function.

- The callback function calls [`Buffer::slice`] and then
  [`BufferSlice::get_mapped_range_mut`] to obtain a [`BufferViewMut`], which
  dereferences to a `&mut [u8]` slice referring to the buffer's bytes.

- It then uses the [`bytemuck`] crate to turn the `&mut [u8]` into a `&mut
  [f32]`, and calls the slice [`fill`] method to fill the buffer with a
  useful value.

- Finally, the callback drops the view and calls [`Buffer::unmap`] to unmap
  the buffer. In real code, the callback would also need to do some sort of
  synchronization to let the rest of the program know that it has completed
  its work.

If using [`map_async`] directly is awkward, you may find it more convenient to
use [`Queue::write_buffer`] and [`util::DownloadBuffer::read_buffer`].
However, those each have their own tradeoffs; the asynchronous nature of GPU
execution makes it hard to avoid friction altogether.

[`Arc`]: std::sync::Arc
[`map_async`]: BufferSlice::map_async
[`bytemuck`]: https://crates.io/crates/bytemuck
[`fill`]: slice::fill

## Mapping buffers on the web

When compiled to WebAssembly and running in a browser content process,
`wgpu` implements its API in terms of the browser's WebGPU implementation.
In this context, `wgpu` is further isolated from the GPU:

- Depending on the browser's WebGPU implementation, mapping and unmapping
  buffers probably entails copies between WebAssembly linear memory and the
  graphics driver's buffers.

- All modern web browsers isolate web content in its own sandboxed process,
  which can only interact with the GPU via interprocess communication (IPC).
  Although most browsers' IPC systems use shared memory for large data
  transfers, there will still probably need to be copies into and out of the
  shared memory buffers.

All of these copies contribute to the cost of buffer mapping in this
configuration.

[`usage`]: BufferDescriptor::usage
[mac]: BufferDescriptor::mapped_at_creation
[`MAP_READ`]: BufferUsages::MAP_READ
[`MAP_WRITE`]: BufferUsages::MAP_WRITE
[`DeviceExt::create_buffer_init()`]: util::DeviceExt::create_buffer_init

**Methods:**

- `fn as_entire_binding(self: &Self) -> BindingResource` - Return the binding view of the entire buffer.
- `fn as_entire_buffer_binding(self: &Self) -> BufferBinding` - Return the binding view of the entire buffer.
- `fn as_hal<A>(self: &Self) -> Option<impl Trait>` - Get the [`wgpu_hal`] buffer from this `Buffer`.
- `fn slice<S>(self: &Self, bounds: S) -> BufferSlice` - Returns a [`BufferSlice`] referring to the portion of `self`'s contents
- `fn unmap(self: &Self)` - Unmaps the buffer from host memory.
- `fn destroy(self: &Self)` - Destroy the associated native resources as soon as possible.
- `fn size(self: &Self) -> BufferAddress` - Returns the length of the buffer allocation in bytes.
- `fn usage(self: &Self) -> BufferUsages` - Returns the allowed usages for this `Buffer`.
- `fn map_async<S, impl FnOnce(Result<(), BufferAsyncError>) + WasmNotSend + 'static>(self: &Self, mode: MapMode, bounds: S, callback: impl Trait)` - Map the buffer to host (CPU) memory, making it available for reading or writing via
- `fn get_mapped_range<S>(self: &Self, bounds: S) -> Result<BufferView, MapRangeError>` - Gain read-only access to the bytes of a [mapped] [`Buffer`].
- `fn get_mapped_range_mut<S>(self: &Self, bounds: S) -> Result<BufferViewMut, MapRangeError>` - Gain write access to the bytes of a [mapped] [`Buffer`].

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`



## wgpu::api::buffer::BufferAsyncError

*Struct*

Error occurred when trying to async map a buffer.

**Unit Struct**

**Traits:** Eq, Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu::api::buffer::BufferDescriptor

*Type Alias*: `wgt::BufferDescriptor<Label<'a>>`

Describes a [`Buffer`].

For use with [`Device::create_buffer`].

Corresponds to [WebGPU `GPUBufferDescriptor`](
https://gpuweb.github.io/gpuweb/#dictdef-gpubufferdescriptor).



## wgpu::api::buffer::BufferSlice

*Struct*

A slice of a [`Buffer`], to be mapped, used for vertex or index data, or the like.

You can create a `BufferSlice` by calling [`Buffer::slice`]:

```no_run
# let buffer: wgpu::Buffer = todo!();
let slice = buffer.slice(10..20);
```

This returns a slice referring to the second ten bytes of `buffer`. To get a
slice of the entire `Buffer`:

```no_run
# let buffer: wgpu::Buffer = todo!();
let whole_buffer_slice = buffer.slice(..);
```

You can pass buffer slices to methods like [`RenderPass::set_vertex_buffer`]
and [`RenderPass::set_index_buffer`] to indicate which portion of the buffer
a draw call should consult. You can also convert it to a [`BufferBinding`]
with `.try_into()`, which fails if the slice length is 0.

To access the slice's contents on the CPU, you must first [map] the buffer,
and then call [`BufferSlice::get_mapped_range`] or
[`BufferSlice::get_mapped_range_mut`] to obtain a view of the slice's
contents. See the documentation on [mapping][map] for more details,
including example code.

Unlike a Rust shared slice `&[T]`, whose existence guarantees that
nobody else is modifying the `T` values to which it refers, a
[`BufferSlice`] doesn't guarantee that the buffer's contents aren't
changing. You can still record and submit commands operating on the
buffer while holding a [`BufferSlice`]. A [`BufferSlice`] simply
represents a certain range of the buffer's bytes.

The `BufferSlice` type is unique to the Rust API of `wgpu`. In the WebGPU
specification, an offset and size are specified as arguments to each call
working with the [`Buffer`], instead.

[map]: Buffer#mapping-buffers

**Generic Parameters:**
- 'a

**Methods:**

- `fn slice<S>(self: &Self, bounds: S) -> BufferSlice<'a>` - Return another [`BufferSlice`] referring to the portion of `self`'s contents
- `fn map_async<impl FnOnce(Result<(), BufferAsyncError>) + WasmNotSend + 'static>(self: &Self, mode: MapMode, callback: impl Trait)` - Map the buffer to host (CPU) memory, making it available for reading or writing via
- `fn get_mapped_range(self: &Self) -> Result<BufferView, MapRangeError>` - Gain read-only access to the bytes of a [mapped] [`Buffer`].
- `fn get_mapped_range_mut(self: &Self) -> Result<BufferViewMut, MapRangeError>` - Gain write-only access to the bytes of a [mapped] [`Buffer`].
- `fn buffer(self: &Self) -> &'a Buffer` - Returns the buffer this is a slice of.
- `fn offset(self: &Self) -> BufferAddress` - Returns the offset in [`Self::buffer()`] this slice starts at.
- `fn size(self: &Self) -> BufferAddress` - Returns the size of this slice.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu::api::buffer::BufferView

*Struct*

A read-only view of a mapped buffer's bytes.

To get a `BufferView`, first [map] the buffer, and then
call `buffer.slice(range).get_mapped_range()`.

`BufferView` dereferences to `&[u8]`, so you can use all the usual Rust
slice methods to access the buffer's contents. It also implements
`AsRef<[u8]>`, if that's more convenient.

Before the buffer can be unmapped, all `BufferView`s observing it
must be dropped. Otherwise, the call to [`Buffer::unmap`] will panic.

For example code, see the documentation on [mapping buffers][map].

[map]: Buffer#mapping-buffers
[`map_async`]: BufferSlice::map_async

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &[u8]`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[u8]`
- **Drop**
  - `fn drop(self: & mut Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu::api::buffer::BufferViewMut

*Struct*

A write-only view of a mapped buffer's bytes.

To get a `BufferViewMut`, first [map] the buffer, and then
call `buffer.slice(range).get_mapped_range_mut()`.

Because Rust has no write-only reference type
(`&[u8]` is read-only and `&mut [u8]` is read-write),
this type does not dereference to a slice in the way that [`BufferView`] does.
Instead, [`.slice()`][BufferViewMut::slice] returns a special [`WriteOnly`] pointer type,
and there are also a few convenience methods such as [`BufferViewMut::copy_from_slice()`].

Before the buffer can be unmapped, all `BufferViewMut`s observing it
must be dropped. Otherwise, the call to [`Buffer::unmap`] will panic.

For example code, see the documentation on [mapping buffers][map].

[map]: Buffer#mapping-buffers

**Methods:**

- `fn len(self: &Self) -> usize` - Returns the length of this view; the number of bytes to be written.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the view has a length of 0.
- `fn slice<'a, S>(self: &'a  mut Self, bounds: S) -> WriteOnly<'a, [u8]>` - Returns a [`WriteOnly`] reference to a portion of this.
- `fn copy_from_slice(self: & mut Self, src: &[u8])` - Copies all elements from src into `self`.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Drop**
  - `fn drop(self: & mut Self)`



## wgpu::api::buffer::MapMode

*Enum*

Type of buffer mapping.

**Variants:**
- `Read` - Map only for reading
- `Write` - Map only for writing

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu::api::buffer::MapRangeError

*Struct*

Error returned by [`BufferSlice::get_mapped_range`] and [`BufferSlice::get_mapped_range_mut`].

Corresponds to the `OperationError` thrown by
[`getMappedRange()`](https://gpuweb.github.io/gpuweb/#dom-gpubuffer-getmappedrange)
in the WebGPU spec.

**Tuple Struct**: `()`

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



