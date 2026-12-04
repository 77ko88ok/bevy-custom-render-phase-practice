**bevy_ecs > world > entity_access > filtered > FilteredEntityRef**

# Module: world::entity_access::filtered::FilteredEntityRef

## Contents

**Functions**

- [`contains`](#contains) - Returns `true` if the current entity has a component of type `T`.
- [`contains_id`](#contains_id) - Returns `true` if the current entity has a component identified by `component_id`.
- [`contains_type_id`](#contains_type_id) - Returns `true` if the current entity has a component with the type identified by `type_id`.
- [`get`](#get) - Gets access to the component of type `T` for the current entity.
- [`get_change_ticks`](#get_change_ticks) - Retrieves the change ticks for the given component. This can be useful for implementing change

---

## bevy_ecs::world::entity_access::filtered::FilteredEntityRef::contains

*Function*

Returns `true` if the current entity has a component of type `T`.
Otherwise, this returns `false`.

## Notes

If you do not know the concrete type of a component, consider using
[`Self::contains_id`] or [`Self::contains_type_id`].

```rust
fn contains<T>(self: &Self) -> bool
```



## bevy_ecs::world::entity_access::filtered::FilteredEntityRef::contains_id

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



## bevy_ecs::world::entity_access::filtered::FilteredEntityRef::contains_type_id

*Function*

Returns `true` if the current entity has a component with the type identified by `type_id`.
Otherwise, this returns false.

## Notes

- If you know the concrete type of the component, you should prefer [`Self::contains`].
- If you have a [`ComponentId`] instead of a [`TypeId`], consider using [`Self::contains_id`].

```rust
fn contains_type_id(self: &Self, type_id: TypeId) -> bool
```



## bevy_ecs::world::entity_access::filtered::FilteredEntityRef::get

*Function*

Gets access to the component of type `T` for the current entity.
Returns `None` if the entity does not have a component of type `T`.

```rust
fn get<T>(self: &Self) -> Option<&'w T>
```



## bevy_ecs::world::entity_access::filtered::FilteredEntityRef::get_change_ticks

*Function*

Retrieves the change ticks for the given component. This can be useful for implementing change
detection in custom runtimes.

```rust
fn get_change_ticks<T>(self: &Self) -> Option<ComponentTicks>
```



