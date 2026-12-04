**bevy_render > slab_allocator > SlabAllocator**

# Module: slab_allocator::SlabAllocator

## Contents

**Functions**

- [`clear_displaced_keys`](#clear_displaced_keys) - Drops the accumulated [`Self::keys_displaced_by_slab_growth`], starting a new round of
- [`copy_element_data`](#copy_element_data) - Copies data into an allocated slab.
- [`keys_displaced_by_slab_growth`](#keys_displaced_by_slab_growth) - The keys that were already resident in a slab and had the [`Buffer`] behind them replaced by
- [`stage_allocation`](#stage_allocation) - Creates an [`AllocationStage`], enabling batched allocation of objects
- [`stage_deallocation`](#stage_deallocation) - Creates a [`DeallocationStage`], enabling batched deallocation.

---

## bevy_render::slab_allocator::SlabAllocator::clear_displaced_keys

*Function*

Drops the accumulated [`Self::keys_displaced_by_slab_growth`], starting a new round of
invalidations.

```rust
fn clear_displaced_keys(self: & mut Self)
```



## bevy_render::slab_allocator::SlabAllocator::copy_element_data

*Function*

Copies data into an allocated slab.

`len` specifies the size of the data to be copied *in bytes*. The given
`fill_data` callback is expected to write the data into the given slice;
this callback approach avoids a copy.

```rust
fn copy_element_data<impl Fn(WriteOnly<[u8]>)>(self: & mut Self, key: &<I as >::Key, len: usize, fill_data: impl Trait, render_device: &RenderDevice, render_queue: &RenderQueue)
```



## bevy_render::slab_allocator::SlabAllocator::keys_displaced_by_slab_growth

*Function*

The keys that were already resident in a slab and had the [`Buffer`] behind them replaced by
that slab growing, so that consumers caching buffers can rebuild just the affected entries.

This accumulates until [`Self::clear_displaced_keys`], so it is only correct
for a consumer that runs after the allocator has been updated for the frame and before the
list is cleared.

```rust
fn keys_displaced_by_slab_growth(self: &Self) -> &[<I as >::Key]
```



## bevy_render::slab_allocator::SlabAllocator::stage_allocation

*Function*

Creates an [`AllocationStage`], enabling batched allocation of objects
in this slab.

Allocation of objects in the slab requires calling this function,
calling [`AllocationStage::allocate`] on the resulting
[`AllocationStage`], and finally calling [`AllocationStage::commit`].
Grouping allocations into a batch, preferably at most one per frame, is
the most efficient way to perform many allocations at once.

```rust
fn stage_allocation(self: & mut Self) -> AllocationStage<I>
```



## bevy_render::slab_allocator::SlabAllocator::stage_deallocation

*Function*

Creates a [`DeallocationStage`], enabling batched deallocation.

Deallocation of objects in the slab requires calling this function,
calling [`DeallocationStage::free`] on the resulting
[`DeallocationStage`], and finally calling
[`DeallocationStage::commit`]. Grouping deallocations into a batch,
preferably at most one per frame, is the most efficient way to perform
many deallocations at once.

```rust
fn stage_deallocation(self: & mut Self) -> DeallocationStage<I>
```



