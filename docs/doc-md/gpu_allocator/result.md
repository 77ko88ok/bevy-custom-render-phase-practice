**gpu_allocator > result**

# Module: result

## Contents

**Enums**

- [`AllocationError`](#allocationerror)

**Type Aliases**

- [`Result`](#result)

---

## gpu_allocator::result::AllocationError

*Enum*

**Variants:**
- `OutOfMemory`
- `FailedToMap(alloc::string::String)`
- `NoCompatibleMemoryTypeFound`
- `InvalidAllocationCreateDesc`
- `InvalidAllocatorCreateDesc(alloc::string::String)`
- `Internal(alloc::string::String)`
- `BarrierLayoutNeedsDevice10`
- `CastableFormatsRequiresEnhancedBarriers`
- `CastableFormatsRequiresAtLeastDevice12`

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## gpu_allocator::result::Result

*Type Alias*: `::core::result::Result<V, E>`



