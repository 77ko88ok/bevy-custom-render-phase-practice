**gpu_allocator**

# Module: gpu_allocator

## Contents

**Modules**

- [`d3d12`](#d3d12)
- [`vulkan`](#vulkan)

**Structs**

- [`AllocationSizes`](#allocationsizes) - The sizes of the memory blocks that the allocator will create.
- [`AllocatorDebugSettings`](#allocatordebugsettings)

**Enums**

- [`MemoryLocation`](#memorylocation)

---

## gpu_allocator::AllocationSizes

*Struct*

The sizes of the memory blocks that the allocator will create.

Useful for tuning the allocator to your application's needs. For example most games will be fine with the default
values, but eg. an app might want to use smaller block sizes to reduce the amount of memory used.

Clamped between 4MB and 256MB, and rounds up to the nearest multiple of 4MB for alignment reasons.

Note that these limits only apply to shared memory blocks that can hold multiple allocations.
If an allocation does not fit within the corresponding maximum block size, it will be placed
in a dedicated memory block holding only this allocation, without limitations other than what
the underlying hardware and driver are able to provide.

# Fixed or growable block size

This structure represents ranges of allowed sizes for shared memory blocks.
By default, if the upper bounds are not extended using `with_max_*_memblock_size`,
the allocator will be configured to use a fixed memory block size for shared
allocations.

Otherwise, the allocator will pick a memory block size within the specifed
range, depending on the number of existing allocations for the memory
type.

As a rule of thumb, the allocator will start with the minimum block size
and double the size with each new allocation, up to the specified maximum
block size. This growth is tracked independently for each memory type.
The block size also decreases when blocks are deallocated.

# Example

```
use gpu_allocator::AllocationSizes;
const MB: u64 = 1024 * 1024;
// This configuration uses fixed memory block sizes.
let fixed = AllocationSizes::new(256 * MB, 64 * MB);

// This configuration starts with 8MB memory blocks
// and grows the block size of a given memory type each
// time a new allocation is needed, up to a limit of
// 256MB for device memory and 64MB for host memory.
let growing = AllocationSizes::new(8 * MB, 8 * MB)
    .with_max_device_memblock_size(256 * MB)
    .with_max_host_memblock_size(64 * MB);
```

**Methods:**

- `fn new(device_memblock_size: u64, host_memblock_size: u64) -> Self` - Sets the minimum device and host memory block sizes.
- `fn with_max_device_memblock_size(self: Self, size: u64) -> Self` - Sets the maximum device memblock size, in bytes.
- `fn with_max_host_memblock_size(self: Self, size: u64) -> Self` - Sets the maximum host memblock size, in bytes.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gpu_allocator::AllocatorDebugSettings

*Struct*

**Fields:**
- `log_memory_information: bool` - Logs out debugging information about the various heaps the current device has on startup
- `log_leaks_on_shutdown: bool` - Logs out all memory leaks on shutdown with log level Warn
- `log_allocations: bool` - Log out every allocation as it's being made with log level Debug, rather spammy so off by default
- `log_frees: bool` - Log out every free that is being called with log level Debug, rather spammy so off by default

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## gpu_allocator::MemoryLocation

*Enum*

**Variants:**
- `Unknown` - The allocated resource is stored at an unknown memory location; let the driver decide what's the best location
- `GpuOnly` - Store the allocation in GPU only accessible memory - typically this is the faster GPU resource and this should be
- `CpuToGpu` - Memory useful for uploading data to the GPU and potentially for constant buffers
- `GpuToCpu` - Memory useful for CPU readback of data

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## Module: d3d12



## Module: vulkan



