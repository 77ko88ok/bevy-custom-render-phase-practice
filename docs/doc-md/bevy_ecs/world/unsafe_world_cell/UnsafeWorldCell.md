**bevy_ecs > world > unsafe_world_cell > UnsafeWorldCell**

# Module: world::unsafe_world_cell::UnsafeWorldCell

## Contents

**Functions**

- [`archetypes`](#archetypes) - Retrieves this world's [`Archetypes`] collection.
- [`as_ptr_mut`](#as_ptr_mut) - Creates a pointer from [`UnsafeWorldCell`] that allows mutable access.
- [`as_ptr_ref`](#as_ptr_ref) - Creates a pointer from [`UnsafeWorldCell`] that does not allow mutable access.
- [`get_non_send`](#get_non_send) - Gets a reference to non-send data of the given type if it exists
- [`get_non_send_mut`](#get_non_send_mut) - Gets a mutable reference to the non-send data of the given type if it exists
- [`get_resource`](#get_resource) - Gets a reference to the resource of the given type if it exists
- [`get_resource_mut`](#get_resource_mut) - Gets a mutable reference to the resource of the given type if it exists
- [`increment_change_tick`](#increment_change_tick) - Increments the world's current change tick and returns the old value.
- [`world_mut`](#world_mut) - Gets a mutable reference to the [`World`] this [`UnsafeWorldCell`] belongs to.

---

## bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell::archetypes

*Function*

Retrieves this world's [`Archetypes`] collection.

```rust
fn archetypes(self: Self) -> &'w Archetypes
```



## bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell::as_ptr_mut

*Function*

Creates a pointer from [`UnsafeWorldCell`] that allows mutable access.

This function is safe because to use a raw pointer once must dereference it in an unsafe
block

```rust
fn as_ptr_mut(self: Self) -> *mut World
```



## bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell::as_ptr_ref

*Function*

Creates a pointer from [`UnsafeWorldCell`] that does not allow mutable access.

This function is safe because to use a raw pointer once must dereference it in an unsafe
block

```rust
fn as_ptr_ref(self: Self) -> *const World
```



## bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell::get_non_send

*Function*

Gets a reference to non-send data of the given type if it exists

# Safety
It is the caller's responsibility to ensure that
- the [`UnsafeWorldCell`] has permission to access the data
- no mutable reference to the data exists at the same time

```rust
fn get_non_send<R>(self: Self) -> Option<&'w R>
```



## bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell::get_non_send_mut

*Function*

Gets a mutable reference to the non-send data of the given type if it exists

# Safety
It is the caller's responsibility to ensure that
- the [`UnsafeWorldCell`] has permission to access the data mutably
- no other references to the data exist at the same time

```rust
fn get_non_send_mut<R>(self: Self) -> Option<Mut<'w, R>>
```



## bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell::get_resource

*Function*

Gets a reference to the resource of the given type if it exists

# Safety
It is the caller's responsibility to ensure that
- the [`UnsafeWorldCell`] has permission to access the resource
- no mutable reference to the resource exists at the same time

```rust
fn get_resource<R>(self: Self) -> Option<&'w R>
```



## bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell::get_resource_mut

*Function*

Gets a mutable reference to the resource of the given type if it exists

# Safety
It is the caller's responsibility to ensure that
- the [`UnsafeWorldCell`] has permission to access the resource mutably
- no other references to the resource exist at the same time

```rust
fn get_resource_mut<R>(self: Self) -> Option<Mut<'w, R>>
```



## bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell::increment_change_tick

*Function*

Increments the world's current change tick and returns the old value.

```rust
fn increment_change_tick(self: Self) -> Tick
```



## bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell::world_mut

*Function*

Gets a mutable reference to the [`World`] this [`UnsafeWorldCell`] belongs to.
This is an incredibly error-prone operation and is only valid in a small number of circumstances.

Calling this method implies mutable access to the *whole* world (see first point on safety section
below), which includes all entities, components, and resources. Notably, calling this on
[`WorldQuery::init_fetch`](crate::query::WorldQuery::init_fetch) and
[`SystemParam::get_param`](crate::system::SystemParam::get_param) are most likely *unsound* unless
you can prove that the underlying [`World`] is exclusive, which in normal circumstances is not.

# Safety
- `self` must have been obtained from a call to [`World::as_unsafe_world_cell`]
  (*not* `as_unsafe_world_cell_readonly` or any other method of construction that
  does not provide mutable access to the entire world).
  - This means that if you have an `UnsafeWorldCell` that you didn't create yourself,
    it is likely *unsound* to call this method.
- The returned `&mut World` *must* be unique: it must never be allowed to exist
  at the same time as any other borrows of the world or any accesses to its data.
  This includes safe ways of accessing world data, such as [`UnsafeWorldCell::archetypes`].
  - The `&mut World` *may* exist at the same time as instances of `UnsafeWorldCell`,
    so long as none of those instances are used to access world data in any way
    while the mutable borrow is active.
  - When called from within `bevy_ecs`: The `&mut World` *may* exist at the same time as borrows of
    any data the world holds behind a pointer (e.g. into an archetype), as long as the `&mut World`
    is never used to dereference that pointer.

[//]: # (This test fails miri.)
```no_run
# use bevy_ecs::prelude::*;
# #[derive(Component)] struct Player;
# fn store_but_dont_use<T>(_: T) {}
# let mut world = World::new();
// Make an UnsafeWorldCell.
let world_cell = world.as_unsafe_world_cell();

// SAFETY: `world_cell` was originally created from `&mut World`.
// We must be sure not to access any world data while `world_mut` is active.
let world_mut = unsafe { world_cell.world_mut() };

// We can still use `world_cell` so long as we don't access the world with it.
store_but_dont_use(world_cell);

// !!This is unsound!! Even though this method is safe, we cannot call it until
// `world_mut` is no longer active.
let tick = world_cell.change_tick();

// Use mutable access to spawn an entity.
world_mut.spawn(Player);

// Since we never use `world_mut` after this, the borrow is released
// and we are once again allowed to access the world using `world_cell`.
let archetypes = world_cell.archetypes();
```

```rust
fn world_mut(self: Self) -> &'w  mut World
```



