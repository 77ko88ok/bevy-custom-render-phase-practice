**gpu_allocator > vulkan > Allocation**

# Module: vulkan::Allocation

## Contents

**Functions**

- [`offset`](#offset) - Returns the offset of the allocation on the [`vk::DeviceMemory`].
- [`try_as_mapped_slab`](#try_as_mapped_slab) - Tries to borrow the CPU-mapped memory that backs this allocation as a [`presser::Slab`], which you can then

---

## gpu_allocator::vulkan::Allocation::offset

*Function*

Returns the offset of the allocation on the [`vk::DeviceMemory`].
When binding the memory to a buffer or image, this offset needs to be supplied as well.

```rust
fn offset(self: &Self) -> u64
```



## gpu_allocator::vulkan::Allocation::try_as_mapped_slab

*Function*

Tries to borrow the CPU-mapped memory that backs this allocation as a [`presser::Slab`], which you can then
use to safely copy data into the raw, potentially-uninitialized buffer.
See [the documentation of Allocation][Allocation#example] for an example of this.

Returns [`None`] if `self.mapped_ptr()` is `None`, or if `self.size()` is greater than `isize::MAX` because
this could lead to undefined behavior.

Note that [`Allocation`] implements [`Slab`] natively, so you can actually pass this allocation as a [`Slab`]
directly. However, if `self` is not actually a valid [`Slab`] (this function would return `None` as described above),
then trying to use it as a [`Slab`] will panic.

# Safety

See the note about safety in [the documentation of Allocation][Allocation#safety]

[`Slab`]: presser::Slab

```rust
fn try_as_mapped_slab<'a>(self: &'a  mut Self) -> Option<MappedAllocationSlab<'a>>
```



