**bevy_ecs > world > entity_access > filtered > FilteredEntityMut**

# Module: world::entity_access::filtered::FilteredEntityMut

## Contents

**Functions**

- [`contains`](#contains) - Returns `true` if the current entity has a component of type `T`.
- [`contains_id`](#contains_id) - Returns `true` if the current entity has a component identified by `component_id`.
- [`contains_type_id`](#contains_type_id) - Returns `true` if the current entity has a component with the type identified by `type_id`.
- [`get`](#get) - Gets access to the component of type `T` for the current entity.
- [`get_change_ticks`](#get_change_ticks) - Retrieves the change ticks for the given component. This can be useful for implementing change
- [`get_mut`](#get_mut) - Gets mutable access to the component of type `T` for the current entity.
- [`get_mut_by_id`](#get_mut_by_id) - Gets a [`MutUntyped`] of the component of the given [`ComponentId`] from the entity.
- [`into_mut`](#into_mut) - Consumes self and gets mutable access to the component of type `T`

---

## bevy_ecs::world::entity_access::filtered::FilteredEntityMut::contains

*Function*

Returns `true` if the current entity has a component of type `T`.
Otherwise, this returns `false`.

## Notes

If you do not know the concrete type of a component, consider using
[`Self::contains_id`] or [`Self::contains_type_id`].

```rust
fn contains<T>(self: &Self) -> bool
```



## bevy_ecs::world::entity_access::filtered::FilteredEntityMut::contains_id

*Function*

Returns `true` if the current entity has a component identified by `component_id`.
Otherwise, this returns false.

## Notes

- If you know the concrete type of the component, you should prefer [`Self::contains`].
- If you know the component's [`TypeId`] but not its [`ComponentId`], consider using
  [`Self::contains_type_id`].

```rust
fn contains_id(self: &Self, component_id: ComponentId) -> bool
```



## bevy_ecs::world::entity_access::filtered::FilteredEntityMut::contains_type_id

*Function*

Returns `true` if the current entity has a component with the type identified by `type_id`.
Otherwise, this returns false.

## Notes

- If you know the concrete type of the component, you should prefer [`Self::contains`].
- If you have a [`ComponentId`] instead of a [`TypeId`], consider using [`Self::contains_id`].

```rust
fn contains_type_id(self: &Self, type_id: TypeId) -> bool
```



## bevy_ecs::world::entity_access::filtered::FilteredEntityMut::get

*Function*

Gets access to the component of type `T` for the current entity.
Returns `None` if the entity does not have a component of type `T`.

```rust
fn get<T>(self: &Self) -> Option<&T>
```



## bevy_ecs::world::entity_access::filtered::FilteredEntityMut::get_change_ticks

*Function*

Retrieves the change ticks for the given component. This can be useful for implementing change
detection in custom runtimes.

```rust
fn get_change_ticks<T>(self: &Self) -> Option<ComponentTicks>
```



## bevy_ecs::world::entity_access::filtered::FilteredEntityMut::get_mut

*Function*

Gets mutable access to the component of type `T` for the current entity.
Returns `None` if the entity does not have a component of type `T` or if
the access does not include write access to `T`.

```rust
fn get_mut<T>(self: & mut Self) -> Option<Mut<T>>
```



## bevy_ecs::world::entity_access::filtered::FilteredEntityMut::get_mut_by_id

*Function*

Gets a [`MutUntyped`] of the component of the given [`ComponentId`] from the entity.

**You should prefer to use the typed API [`Self::get_mut`] where possible and only
use this in cases where the actual component types are not known at
compile time.**

Unlike [`FilteredEntityMut::get_mut`], this returns a raw pointer to the component,
which is only valid while the [`FilteredEntityMut`] is alive.

```rust
fn get_mut_by_id(self: & mut Self, component_id: ComponentId) -> Option<MutUntyped>
```



## bevy_ecs::world::entity_access::filtered::FilteredEntityMut::into_mut

*Function*

Consumes self and gets mutable access to the component of type `T`
with the world `'w` lifetime for the current entity.
Returns `None` if the entity does not have a component of type `T`.

```rust
fn into_mut<T>(self: Self) -> Option<Mut<'w, T>>
```



