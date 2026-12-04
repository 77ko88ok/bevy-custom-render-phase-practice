**wgpu_types > counters**

# Module: counters

## Contents

**Structs**

- [`AllocationReport`](#allocationreport) - Describes an allocation in the [`AllocatorReport`].
- [`AllocatorReport`](#allocatorreport) - A report that can be generated for informational purposes using `Allocator::generate_report()`.
- [`CoreCounters`](#corecounters) - `wgpu-core`'s part of [`InternalCounters`].
- [`HalCounters`](#halcounters) - `wgpu-hal`'s part of [`InternalCounters`].
- [`InternalCounter`](#internalcounter) - An internal counter for debugging purposes
- [`InternalCounters`](#internalcounters) - All internal counters, exposed for debugging purposes.
- [`MemoryBlockReport`](#memoryblockreport) - Describes a memory block in the [`AllocatorReport`].

---

## wgpu_types::counters::AllocationReport

*Struct*

Describes an allocation in the [`AllocatorReport`].

**Fields:**
- `name: alloc::string::String` - The name provided to the `allocate()` function.
- `offset: u64` - The offset in bytes of the allocation in its memory block.
- `size: u64` - The size in bytes of the allocation.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::counters::AllocatorReport

*Struct*

A report that can be generated for informational purposes using `Allocator::generate_report()`.

**Fields:**
- `allocations: alloc::vec::Vec<AllocationReport>` - All live allocations, sub-allocated from memory blocks.
- `blocks: alloc::vec::Vec<MemoryBlockReport>` - All memory blocks.
- `total_allocated_bytes: u64` - Sum of the memory used by all allocations, in bytes.
- `total_reserved_bytes: u64` - Sum of the memory reserved by all memory blocks including unallocated regions, in bytes.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::counters::CoreCounters

*Struct*

`wgpu-core`'s part of [`InternalCounters`].

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## wgpu_types::counters::HalCounters

*Struct*

`wgpu-hal`'s part of [`InternalCounters`].

**Fields:**
- `buffers: InternalCounter`
- `textures: InternalCounter`
- `texture_views: InternalCounter`
- `bind_groups: InternalCounter`
- `bind_group_layouts: InternalCounter`
- `render_pipelines: InternalCounter`
- `compute_pipelines: InternalCounter`
- `ray_tracing_pipelines: InternalCounter`
- `pipeline_layouts: InternalCounter`
- `samplers: InternalCounter`
- `command_encoders: InternalCounter`
- `shader_modules: InternalCounter`
- `query_sets: InternalCounter`
- `fences: InternalCounter`
- `buffer_memory: InternalCounter` - Amount of allocated gpu memory attributed to buffers, in bytes.
- `texture_memory: InternalCounter` - Amount of allocated gpu memory attributed to textures, in bytes.
- `acceleration_structure_memory: InternalCounter` - Amount of allocated gpu memory attributed to acceleration structures, in bytes.
- `memory_allocations: InternalCounter` - Number of gpu memory allocations.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_types::counters::InternalCounter

*Struct*

An internal counter for debugging purposes

Internally represented as an atomic isize if the `counters` feature is enabled,
or compiles to nothing otherwise.

**Methods:**

- `fn new() -> Self` - Creates a counter with value 0.
- `fn read(self: &Self) -> isize` - Get the counter's value.
- `fn take(self: &Self) -> isize` - Get and reset the counter's value.
- `fn add(self: &Self, _val: isize)` - Increment the counter by the provided amount.
- `fn sub(self: &Self, _val: isize)` - Decrement the counter by the provided amount.
- `fn set(self: &Self, _val: isize)` - Sets the counter to the provided value.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::counters::InternalCounters

*Struct*

All internal counters, exposed for debugging purposes.

Obtain this from
[`Device::get_internal_counters()`](../wgpu/struct.Device.html#method.get_internal_counters).

**Fields:**
- `core: CoreCounters` - `wgpu-core` counters.
- `hal: HalCounters` - `wgpu-hal` counters.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## wgpu_types::counters::MemoryBlockReport

*Struct*

Describes a memory block in the [`AllocatorReport`].

**Fields:**
- `size: u64` - The size in bytes of this memory block.
- `allocations: core::ops::Range<usize>` - The range of allocations in [`AllocatorReport::allocations`] that are associated

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



