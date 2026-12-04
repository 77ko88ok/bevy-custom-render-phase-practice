**gpu_allocator > allocator**

# Module: allocator

## Contents

**Structs**

- [`AllocationReport`](#allocationreport) - Describes an allocation in the [`AllocatorReport`].
- [`AllocatorReport`](#allocatorreport) - A report that can be generated for informational purposes using `Allocator::generate_report()`.
- [`MemoryBlockReport`](#memoryblockreport) - Describes a memory block in the [`AllocatorReport`].

---

## gpu_allocator::allocator::AllocationReport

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



## gpu_allocator::allocator::AllocatorReport

*Struct*

A report that can be generated for informational purposes using `Allocator::generate_report()`.

**Fields:**
- `allocations: alloc::vec::Vec<AllocationReport>` - All live allocations, sub-allocated from memory blocks.
- `blocks: alloc::vec::Vec<MemoryBlockReport>` - All memory blocks.
- `total_allocated_bytes: u64` - Sum of the memory used by all allocations, in bytes.
- `total_capacity_bytes: u64` - Sum of the memory capacity of all memory blocks including unallocated regions, in bytes.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## gpu_allocator::allocator::MemoryBlockReport

*Struct*

Describes a memory block in the [`AllocatorReport`].

**Fields:**
- `size: u64` - The size in bytes of this memory block.
- `allocations: core::ops::Range<usize>` - The range of allocations in [`AllocatorReport::allocations`] that are associated

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



