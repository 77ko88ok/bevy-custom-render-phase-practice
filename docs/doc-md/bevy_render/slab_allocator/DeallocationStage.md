**bevy_render > slab_allocator > DeallocationStage**

# Module: slab_allocator::DeallocationStage

## Contents

**Functions**

- [`commit`](#commit) - Performs all the free operations.
- [`free`](#free) - Schedules a free operation for the allocation with the given key.

---

## bevy_render::slab_allocator::DeallocationStage::commit

*Function*

Performs all the free operations.

You must call this method if you called [`Self::free`].

```rust
fn commit(self: Self)
```



## bevy_render::slab_allocator::DeallocationStage::free

*Function*

Schedules a free operation for the allocation with the given key.

Freeing a key that holds no allocation is a no-op, so callers are free to
speculatively free keys that may never have been allocated.

```rust
fn free(self: & mut Self, key: &<I as >::Key)
```



