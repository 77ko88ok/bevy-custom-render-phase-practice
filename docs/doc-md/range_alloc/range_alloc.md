**range_alloc**

# Module: range_alloc

## Contents

**Structs**

- [`RangeAllocationError`](#rangeallocationerror) - The error returned when an allocation cannot be satisfied.
- [`RangeAllocator`](#rangeallocator) - A best-fit range allocator over a generic index type `T`.

---

## range_alloc::RangeAllocationError

*Struct*

The error returned when an allocation cannot be satisfied.

Contains the total free space that is available but fragmented
across non-contiguous ranges.

**Generic Parameters:**
- T

**Fields:**
- `fragmented_free_length: T` - The total length of all free ranges combined. When this is

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## range_alloc::RangeAllocator

*Struct*

A best-fit range allocator over a generic index type `T`.

`RangeAllocator` manages a single contiguous range and hands out
non-overlapping sub-ranges on request. Freed ranges are automatically
merged with their neighbors.

# Example

```
use range_alloc::RangeAllocator;

let mut alloc = RangeAllocator::new(0..100);
let r = alloc.allocate_range(10).unwrap();
assert_eq!(r, 0..10);
alloc.free_range(r);
```

**Generic Parameters:**
- T

**Methods:**

- `fn new(range: Range<T>) -> Self` - Creates a new allocator that manages the given range.
- `fn initial_range(self: &Self) -> &Range<T>` - Returns the full range this allocator was created with
- `fn grow_to(self: & mut Self, new_end: T)` - Extends the allocator's range to a new end value.
- `fn allocate_range(self: & mut Self, length: T) -> Result<Range<T>, RangeAllocationError<T>>` - Allocates a sub-range of the given `length`.
- `fn allocate_range_aligned(self: & mut Self, length: T, alignment: T) -> Result<Range<T>, RangeAllocationError<T>>` - Allocates a sub-range of the given `length` whose start is aligned
- `fn free_range(self: & mut Self, range: Range<T>)` - Returns a previously allocated range to the free pool.
- `fn allocated_ranges(self: &Self) -> impl Trait` - Returns an iterator over all currently allocated (non-free) ranges.
- `fn reset(self: & mut Self)` - Frees all allocations, restoring the allocator to its initial state.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if nothing is currently allocated.
- `fn total_available(self: &Self) -> T` - Returns the total length of all free ranges combined.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



