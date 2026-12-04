**gpu_allocator > vulkan**

# Module: vulkan

## Contents

**Structs**

- [`Allocation`](#allocation) - A piece of allocated memory.
- [`AllocationCreateDesc`](#allocationcreatedesc)
- [`Allocator`](#allocator)
- [`AllocatorCreateDesc`](#allocatorcreatedesc)
- [`MappedAllocationSlab`](#mappedallocationslab) - A wrapper struct over a borrowed [`Allocation`] that infallibly implements [`presser::Slab`].

**Enums**

- [`AllocationScheme`](#allocationscheme)

---

## gpu_allocator::vulkan::Allocation

*Struct*

A piece of allocated memory.

Could be contained in its own individual underlying memory object or as a sub-region
of a larger allocation.

# Copying data into a CPU-mapped [`Allocation`]

You'll very likely want to copy data into CPU-mapped [`Allocation`]s in order to send that data to the GPU.
Doing this data transfer correctly without invoking undefined behavior can be quite fraught and non-obvious<sup>[\[1\]]</sup>.

To help you do this correctly, [`Allocation`] implements [`presser::Slab`], which means you can directly
pass it in to many of `presser`'s [helper functions] (for example, [`copy_from_slice_to_offset`]).

In most cases, this will work perfectly. However, note that if you try to use an [`Allocation`] as a
[`Slab`] and it is not valid to do so (if it is not CPU-mapped or if its `size > isize::MAX`),
you will cause a panic. If you aren't sure about these conditions, you may use [`Allocation::try_as_mapped_slab`].

## Example

Say we've created an [`Allocation`] called `my_allocation`, which is CPU-mapped.
```ignore
let mut my_allocation: Allocation = my_allocator.allocate(...)?;
```

And we want to fill it with some data in the form of a `my_gpu_data: Vec<MyGpuVector>`, defined as such:

```ignore
// note that this is size(12) but align(16), thus we have 4 padding bytes.
// this would mean a `&[MyGpuVector]` is invalid to cast as a `&[u8]`, but
// we can still use `presser` to copy it directly in a valid manner.
#[repr(C, align(16))]
#[derive(Clone, Copy)]
struct MyGpuVertex {
    x: f32,
    y: f32,
    z: f32,
}

let my_gpu_data: Vec<MyGpuData> = make_vertex_data();
```

Depending on how the data we're copying will be used, the Vulkan device may have a minimum
alignment requirement for that data:

```ignore
let min_gpu_align = my_vulkan_device_specifications.min_alignment_thing;
```

Finally, we can use [`presser::copy_from_slice_to_offset_with_align`] to perform the copy,
simply passing `&mut my_allocation` since [`Allocation`] implements [`Slab`].

```ignore
let copy_record = presser::copy_from_slice_to_offset_with_align(
    &my_gpu_data[..], // a slice containing all elements of my_gpu_data
    &mut my_allocation, // our Allocation
    0, // start as close to the beginning of the allocation as possible
    min_gpu_align, // the minimum alignment we queried previously
)?;
```

It's important to note that the data may not have actually been copied starting at the requested
`start_offset` (0 in the example above) depending on the alignment of the underlying allocation
as well as the alignment requirements of `MyGpuVector` and the `min_gpu_align` we passed in. Thus,
we can query the `copy_record` for the actual starting offset:

```ignore
let actual_data_start_offset = copy_record.copy_start_offset;
```

## Safety

It is technically not fully safe to use an [`Allocation`] as a [`presser::Slab`] because we can't validate that the
GPU is not using the data in the buffer while `self` is borrowed. However, trying
to validate this statically is really hard and the community has basically decided that
requiring `unsafe` for functions like this creates too much "unsafe-noise", ultimately making it
harder to debug more insidious unsafety that is unrelated to GPU-CPU sync issues.

So, as would always be the case, you must ensure the GPU
is not using the data in `self` for the duration that you hold the returned [`MappedAllocationSlab`].

[`Slab`]: presser::Slab
[`copy_from_slice_to_offset`]: presser::copy_from_slice_to_offset
[helper functions]: presser#functions
[\[1\]]: presser#motivation

**Methods:**

- `fn try_as_mapped_slab<'a>(self: &'a  mut Self) -> Option<MappedAllocationSlab<'a>>` - Tries to borrow the CPU-mapped memory that backs this allocation as a [`presser::Slab`], which you can then
- `fn chunk_id(self: &Self) -> Option<core::num::NonZeroU64>`
- `fn memory_properties(self: &Self) -> vk::MemoryPropertyFlags` - Returns the [`vk::MemoryPropertyFlags`] of this allocation.
- `fn memory(self: &Self) -> vk::DeviceMemory` - Returns the [`vk::DeviceMemory`] object that is backing this allocation.
- `fn is_dedicated(self: &Self) -> bool` - Returns [`true`] if this allocation is using a dedicated underlying allocation.
- `fn offset(self: &Self) -> u64` - Returns the offset of the allocation on the [`vk::DeviceMemory`].
- `fn size(self: &Self) -> u64` - Returns the size of the allocation
- `fn mapped_ptr(self: &Self) -> Option<core::ptr::NonNull<core::ffi::c_void>>` - Returns a valid mapped pointer if the memory is host visible, otherwise it will return None.
- `fn mapped_slice(self: &Self) -> Option<&[u8]>` - Returns a valid mapped slice if the memory is host visible, otherwise it will return None.
- `fn mapped_slice_mut(self: & mut Self) -> Option<& mut [u8]>` - Returns a valid mapped mutable slice if the memory is host visible, otherwise it will return None.
- `fn is_null(self: &Self) -> bool`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Slab**
  - `fn base_ptr(self: &Self) -> *const u8`
  - `fn base_ptr_mut(self: & mut Self) -> *mut u8`
  - `fn size(self: &Self) -> usize`



## gpu_allocator::vulkan::AllocationCreateDesc

*Struct*

**Generic Parameters:**
- 'a

**Fields:**
- `name: &'a str` - Name of the allocation, for tracking and debugging purposes
- `requirements: vk::MemoryRequirements` - Vulkan memory requirements for an allocation
- `location: crate::MemoryLocation` - Location where the memory allocation should be stored
- `linear: bool` - If the resource is linear (buffer / linear texture) or a regular (tiled) texture.
- `allocation_scheme: AllocationScheme` - Determines how this allocation should be managed.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## gpu_allocator::vulkan::AllocationScheme

*Enum*

**Variants:**
- `DedicatedBuffer(vk::Buffer)` - Perform a dedicated, driver-managed allocation for the given buffer, allowing
- `DedicatedImage(vk::Image)` - Perform a dedicated, driver-managed allocation for the given image, allowing
- `GpuAllocatorManaged` - The memory for this resource will be allocated and managed by gpu-allocator.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## gpu_allocator::vulkan::Allocator

*Struct*

**Methods:**

- `fn new(desc: &AllocatorCreateDesc) -> Result<Self>`
- `fn allocate(self: & mut Self, desc: &AllocationCreateDesc) -> Result<Allocation>`
- `fn free(self: & mut Self, allocation: Allocation) -> Result<()>`
- `fn rename_allocation(self: & mut Self, allocation: & mut Allocation, name: &str) -> Result<()>`
- `fn report_memory_leaks(self: &Self, log_level: Level)`
- `fn generate_report(self: &Self) -> AllocatorReport`
- `fn capacity(self: &Self) -> u64` - Current total capacity of memory blocks allocated on the device, in bytes

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## gpu_allocator::vulkan::AllocatorCreateDesc

*Struct*

**Fields:**
- `instance: ash::Instance`
- `device: ash::Device`
- `physical_device: vk::PhysicalDevice`
- `debug_settings: crate::AllocatorDebugSettings`
- `buffer_device_address: bool`
- `allocation_sizes: crate::AllocationSizes`



## gpu_allocator::vulkan::MappedAllocationSlab

*Struct*

A wrapper struct over a borrowed [`Allocation`] that infallibly implements [`presser::Slab`].

This type should be acquired by calling [`Allocation::try_as_mapped_slab`].

**Generic Parameters:**
- 'a

**Trait Implementations:**

- **Slab**
  - `fn base_ptr(self: &Self) -> *const u8`
  - `fn base_ptr_mut(self: & mut Self) -> *mut u8`
  - `fn size(self: &Self) -> usize`



