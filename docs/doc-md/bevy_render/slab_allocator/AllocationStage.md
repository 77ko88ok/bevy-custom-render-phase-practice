**bevy_render > slab_allocator > AllocationStage**

# Module: slab_allocator::AllocationStage

## Contents

**Functions**

- [`allocate`](#allocate) - Allocates space for an object of the given size with the given key and layout.
- [`commit`](#commit) - Completes the transaction, performing any queued resize operations.

---

## bevy_render::slab_allocator::AllocationStage::allocate

*Function*

Allocates space for an object of the given size with the given key and layout.

If the key already corresponds to a live allocation, that allocation is
freed first. Prefer freeing it through a [`DeallocationStage`] before the
allocation stage begins, so that the allocator has every one of the
frame's holes to choose from rather than just this object's.

```rust
fn allocate(self: & mut Self, key: &<I as >::Key, data_byte_len: u64, layout: <I as >::Layout, settings: &SlabAllocatorSettings)
```



## bevy_render::slab_allocator::AllocationStage::commit

*Function*

Completes the transaction, performing any queued resize operations.

```rust
fn commit(self: Self, render_device: &RenderDevice, render_queue: &RenderQueue)
```



