**bevy_ecs > world > unsafe_world_cell > UnsafeEntityCell**

# Module: world::unsafe_world_cell::UnsafeEntityCell

## Contents

**Functions**

- [`contains`](#contains) - Returns `true` if the current entity has a component of type `T`.
- [`contains_id`](#contains_id) - Returns `true` if the current entity has a component identified by `component_id`.
- [`contains_type_id`](#contains_type_id) - Returns `true` if the current entity has a component with the type identified by `type_id`.
- [`get`](#get) - # Safety
- [`get_change_ticks`](#get_change_ticks) - Retrieves the change ticks for the given component. This can be useful for implementing change
- [`get_mut`](#get_mut) - # Safety
- [`get_mut_assume_mutable`](#get_mut_assume_mutable) - # Safety
- [`get_mut_by_id`](#get_mut_by_id) - Retrieves a mutable untyped reference to the given `entity`'s [`Component`] of the given [`ComponentId`].

---

## bevy_ecs::world::unsafe_world_cell::UnsafeEntityCell::contains

*Function*

Returns `true` if the current entity has a component of type `T`.
Otherwise, this returns `false`.

## Notes

If you do not know the concrete type of a component, consider using
[`Self::contains_id`] or [`Self::contains_type_id`].

```rust
fn contains<T>(self: Self) -> bool
```



## bevy_ecs::world::unsafe_world_cell::UnsafeEntityCell::contains_id

*Function*

Returns `true` if the current entity has a component identified by `component_id`.
Otherwise, this returns false.

## Notes

- If you know the concrete type of the component, you should prefer [`Self::contains`].
- If you know the component's [`TypeId`] but not its [`ComponentId`], consider using
  [`Self::contains_type_id`].

```rust
fn contains_id(self: Self, component_id: ComponentId) -> bool
```



## bevy_ecs::world::unsafe_world_cell::UnsafeEntityCell::contains_type_id

*Function*

Returns `true` if the current entity has a component with the type identified by `type_id`.
Otherwise, this returns false.

## Notes

- If you know the concrete type of the component, you should prefer [`Self::contains`].
- If you have a [`ComponentId`] instead of a [`TypeId`], consider using [`Self::contains_id`].

```rust
fn contains_type_id(self: Self, type_id: TypeId) -> bool
```



## bevy_ecs::world::unsafe_world_cell::UnsafeEntityCell::get

*Function*

# Safety
It is the caller's responsibility to ensure that
- the [`UnsafeEntityCell`] has permission to access the component
- no other mutable references to the component exist at the same time

```rust
fn get<T>(self: Self) -> Option<&'w T>
```



## bevy_ecs::world::unsafe_world_cell::UnsafeEntityCell::get_change_ticks

*Function*

Retrieves the change ticks for the given component. This can be useful for implementing change
detection in custom runtimes.

# Safety
It is the caller's responsibility to ensure that
- the [`UnsafeEntityCell`] has permission to access the component
- no other mutable references to the component exist at the same time

```rust
fn get_change_ticks<T>(self: Self) -> Option<ComponentTicks>
```



## bevy_ecs::world::unsafe_world_cell::UnsafeEntityCell::get_mut

*Function*

# Safety
It is the caller's responsibility to ensure that
- the [`UnsafeEntityCell`] has permission to access the component mutably
- no other references to the component exist at the same time

```rust
fn get_mut<T>(self: Self) -> Option<Mut<'w, T>>
```



## bevy_ecs::world::unsafe_world_cell::UnsafeEntityCell::get_mut_assume_mutable

*Function*

# Safety
It is the caller's responsibility to ensure that
- the [`UnsafeEntityCell`] has permission to access the component mutably
- no other references to the component exist at the same time
- the component `T` is mutable

```rust
fn get_mut_assume_mutable<T>(self: Self) -> Option<Mut<'w, T>>
```



## bevy_ecs::world::unsafe_world_cell::UnsafeEntityCell::get_mut_by_id

*Function*

Retrieves a mutable untyped reference to the given `entity`'s [`Component`] of the given [`ComponentId`].
Returns `None` if the `entity` does not have a [`Component`] of the given type,
or if the component is immutable.

**You should prefer to use the typed API [`UnsafeEntityCell::get_mut`] where possible and only
use this in cases where the actual types are not known at compile time.**

# Safety
It is the caller's responsibility to ensure that
- the [`UnsafeEntityCell`] has permission to access the component mutably
- no other references to the component exist at the same time

```rust
fn get_mut_by_id(self: Self, component_id: ComponentId) -> Result<MutUntyped<'w>, GetEntityMutByIdError>
```



