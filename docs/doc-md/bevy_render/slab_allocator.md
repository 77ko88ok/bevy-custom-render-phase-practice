**bevy_render > slab_allocator**

# Module: slab_allocator

## Contents

**Structs**

- [`AllocationStage`](#allocationstage) - An object that allows batched allocation.
- [`DeallocationStage`](#deallocationstage) - An object that enables batched deallocation.
- [`GeneralSlab`](#generalslab) - A resizable slab that can contain multiple objects.
- [`LargeObjectSlab`](#largeobjectslab) - A slab that contains a single object.
- [`SlabAllocationBufferSlice`](#slaballocationbufferslice) - The hardware buffer that slab-allocated data lives in, as well as the range
- [`SlabAllocator`](#slaballocator) - A general-purpose allocator that manages a set of GPU buffer slabs.
- [`SlabAllocatorSettings`](#slaballocatorsettings) - Tunable parameters that customize the behavior of the allocator.
- [`SlabId`](#slabid) - The index of a single slab.
- [`SlabToReallocate`](#slabtoreallocate) - Holds information about a slab that's scheduled to be allocated or

**Enums**

- [`Slab`](#slab) - Data for a single slab.

**Traits**

- [`SlabItem`](#slabitem) - Describes the type of the data that a [`SlabAllocator`] will store.
- [`SlabItemLayout`](#slabitemlayout) - A trait that defines information necessary to determine the size and

---

## bevy_render::slab_allocator::AllocationStage

*Struct*

An object that allows batched allocation.

In order to perform allocations, you create one of these objects with
[`SlabAllocator::stage_allocation`], allocate into it with
[`Self::allocate`], and finally commit it with [`Self::commit`]. Always
make sure to call [`Self::commit`]; if you don't, buffers that were
supposed to be enlarged won't be.

**Generic Parameters:**
- 'a
- I

**Fields:**
- `allocator: &'a  mut SlabAllocator<I>` - The allocator that we're allocating objects into.

**Methods:**

- `fn allocate(self: & mut Self, key: &<I as >::Key, data_byte_len: u64, layout: <I as >::Layout, settings: &SlabAllocatorSettings)` - Allocates space for an object of the given size with the given key and layout.
- `fn allocate_large(self: & mut Self, key: &<I as >::Key, layout: <I as >::Layout)` - Allocates an object into its own dedicated slab.
- `fn commit(self: Self, render_device: &RenderDevice, render_queue: &RenderQueue)` - Completes the transaction, performing any queued resize operations.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`



## bevy_render::slab_allocator::DeallocationStage

*Struct*

An object that enables batched deallocation.

To free objects from a [`SlabAllocator`], call
[`SlabAllocator::stage_deallocation`] to create a [`DeallocationStage`],
call [`Self::free`] to deallocate objects, and finally call
[`Self::commit`]. You must call [`Self::commit`] in order to ensure that
newly-empty slabs are deallocated.

**Generic Parameters:**
- 'a
- I

**Fields:**
- `allocator: &'a  mut SlabAllocator<I>` - The allocator in which objects are to be freed.

**Methods:**

- `fn free(self: & mut Self, key: &<I as >::Key)` - Schedules a free operation for the allocation with the given key.
- `fn commit(self: Self)` - Performs all the free operations.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`



## bevy_render::slab_allocator::GeneralSlab

*Struct*

A resizable slab that can contain multiple objects.

This is the normal type of slab used for objects that are below the
[`SlabAllocatorSettings::large_threshold`]. Slabs are divided into *slots*,
which are described in detail in the [`SlabItemLayout`] documentation.

**Generic Parameters:**
- I



## bevy_render::slab_allocator::LargeObjectSlab

*Struct*

A slab that contains a single object.

Typically, this is for objects that exceed the
[`SlabAllocatorSettings::large_threshold`]. Additionally, some uses of the
slab allocator may wish to force objects to possess their own slab. For
instance, due to platform limitations (vertex arrays on WebGL 2), the mesh
allocator sometimes needs to place meshes that would otherwise be allocated
together with other meshes in their own slab.

**Generic Parameters:**
- I



## bevy_render::slab_allocator::Slab

*Enum*

Data for a single slab.

**Generic Parameters:**
- I

**Variants:**
- `General(GeneralSlab<I>)` - A slab that can contain multiple objects.
- `LargeObject(LargeObjectSlab<I>)` - A slab that contains a single object.

**Methods:**

- `fn element_class(self: &Self) -> ElementClass` - Returns the type of buffer that this is: vertex, index, metadata or morph target.
- `fn buffer(self: &Self) -> Option<&Buffer>` - Returns the GPU buffer corresponding to this slab, if it's been
- `fn buffer_size(self: &Self) -> u64` - Returns the size of this slab in bytes.
- `fn element_layout(self: &Self) -> &<I as >::Layout` - Returns the [`SlabItemLayout`] associated with this slab.



## bevy_render::slab_allocator::SlabAllocationBufferSlice

*Struct*

The hardware buffer that slab-allocated data lives in, as well as the range
within that buffer.

**Generic Parameters:**
- 'a
- I

**Fields:**
- `buffer: &'a crate::render_resource::Buffer` - The buffer that the data resides in.
- `range: core::ops::Range<u32>` - The range of elements within this buffer that the data resides in,



## bevy_render::slab_allocator::SlabAllocator

*Struct*

A general-purpose allocator that manages a set of GPU buffer slabs.

You can use this allocator to pack data that needs to be accessible by the
GPU into a small set of buffers, known as *slabs*. Each individual slab is
expected to contain homogeneous data of a single type. However, you can use
a single allocator to manage multiple slabs, each of which can have a
different data layout. Objects managed by the allocator are referenced with
a *key* that you can define.

To use this allocator, implement the [`SlabItem`] trait; see the
documentation of that trait for details.

For performance, you'll want to batch your allocation and deallocation
operations to be performed at a single point in the frame. To perform
allocation, call [`Self::stage_allocation`] to obtain an
[`AllocationStage`], call [`AllocationStage::allocate`] to allocate
individual objects, and then *commit* the allocation transaction using
[`AllocationStage::commit`]. Likewise, to perform deallocation, call
[`Self::stage_deallocation`] to obtain a [`DeallocationStage`], call
[`DeallocationStage::free`] to free objects, and then call
[`DeallocationStage::commit`]. Once you've committed an allocation stage,
you can copy new data into the slabs via [`Self::copy_element_data`].

Within each slab, or hardware buffer, the underlying allocation algorithm
is [`offset_allocator`], a Rust port of Sebastian Aaltonen's hard-real-time
C++ `OffsetAllocator`. Slabs start small and then grow as their contents
fill up, up to a maximum size limit. To reduce fragmentation, objects that
are too large bypass this system and receive their own buffers.

The [`SlabAllocatorSettings`] allows you to tune the behavior of the
allocator for better performance with your use case.

See [`crate::mesh::allocator::MeshAllocator`] for an example of usage.

**Generic Parameters:**
- I

**Fields:**
- `slabs: bevy_platform::collections::HashMap<SlabId<I>, Slab<I>>` - Holds all buffers and allocators.
- `key_to_slab: bevy_platform::collections::HashMap<<I as >::Key, SlabId<I>>` - Maps slab allocation keys to the ID of the slabs that hold their data.
- `extra_buffer_usages: wgpu::BufferUsages` - Additional buffer usages to add to any vertex or index buffers created.

**Methods:**

- `fn new() -> Self` - Creates a new empty slab allocator.
- `fn keys_displaced_by_slab_growth(self: &Self) -> &[<I as >::Key]` - The keys that were already resident in a slab and had the [`Buffer`] behind them replaced by
- `fn clear_displaced_keys(self: & mut Self)` - Drops the accumulated [`Self::keys_displaced_by_slab_growth`], starting a new round of
- `fn stage_allocation(self: & mut Self) -> AllocationStage<I>` - Creates an [`AllocationStage`], enabling batched allocation of objects
- `fn stage_deallocation(self: & mut Self) -> DeallocationStage<I>` - Creates a [`DeallocationStage`], enabling batched deallocation.
- `fn buffer_for_slab(self: &Self, slab_id: SlabId<I>) -> Option<&Buffer>` - Returns the GPU buffer corresponding to the slab with the given ID if
- `fn slab_allocation_slice(self: &Self, key: &<I as >::Key, slab_id: SlabId<I>) -> Option<SlabAllocationBufferSlice<I>>` - Given a slab and the key of data located with it, returns the buffer
- `fn slab_count(self: &Self) -> usize` - Get the number of allocated slabs
- `fn slabs_size(self: &Self) -> u64` - Get the total size of all allocated slabs
- `fn copy_element_data<impl Fn(WriteOnly<[u8]>)>(self: & mut Self, key: &<I as >::Key, len: usize, fill_data: impl Trait, render_device: &RenderDevice, render_queue: &RenderQueue)` - Copies data into an allocated slab.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## bevy_render::slab_allocator::SlabAllocatorSettings

*Struct*

Tunable parameters that customize the behavior of the allocator.

Generally, these parameters adjust the tradeoff between memory fragmentation
and performance. You can adjust them as desired for your application. Most
applications can stick with the default values.

**Fields:**
- `min_slab_size: u64` - The minimum size of a slab (hardware buffer), in bytes.
- `max_slab_size: u64` - The maximum size of a slab (hardware buffer), in bytes.
- `large_threshold: u64` - The maximum size of vertex or index data that can be placed in a general
- `growth_factor: f64` - The factor by which we scale a slab when growing it.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## bevy_render::slab_allocator::SlabId

*Struct*

The index of a single slab.

**Generic Parameters:**
- I

**Fields:**
- `id: nonmax::NonMaxU32` - A value that represents the ID of the slab.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`



## bevy_render::slab_allocator::SlabItem

*Trait*

Describes the type of the data that a [`SlabAllocator`] will store.

The actual type that you implement this trait on doesn't matter; only the
associated types [`Self::Key`] and [`Self::Layout`] do. Typically, you
implement this trait on a unit struct.

See [`crate::mesh::allocator::MeshSlabItem`] for an example of usage.

**Methods:**

- `Key`: The key that's used to look up items in the allocator.
- `Layout`: A type that describes the layout of items within a single slab.
- `label`: Returns a suitable debugging label describing the type of elements that



## bevy_render::slab_allocator::SlabItemLayout

*Trait*

A trait that defines information necessary to determine the size and
alignment of objects within a slab.

**Methods:**

- `size`: The size in bytes of a single element.
- `elements_per_slot`: The number of elements that make up a single slot.
- `buffer_usages`: The `wgpu` buffer usages that the slab allocator will specify when



## bevy_render::slab_allocator::SlabToReallocate

*Struct*

Holds information about a slab that's scheduled to be allocated or
reallocated.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



