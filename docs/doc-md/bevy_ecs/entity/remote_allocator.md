**bevy_ecs > entity > remote_allocator**

# Module: entity::remote_allocator

## Contents

**Structs**

- [`RemoteAllocator`](#remoteallocator) - This is a stripped down entity allocator that operates on fewer assumptions than [`EntityAllocator`](super::EntityAllocator).

---

## bevy_ecs::entity::remote_allocator::RemoteAllocator

*Struct*

This is a stripped down entity allocator that operates on fewer assumptions than [`EntityAllocator`](super::EntityAllocator).
As a result, using this will be slower than the main allocator but this offers additional freedoms.
In particular, this type is fully owned, allowing you to allocate entities for a world without locking or holding reference to the world.
This is especially useful in async contexts.

**Methods:**

- `fn alloc(self: &Self) -> Entity` - Allocates an entity remotely.
- `fn is_closed(self: &Self) -> bool` - Returns whether or not this [`RemoteAllocator`] is still connected to its source [`EntityAllocator`](super::EntityAllocator).

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



