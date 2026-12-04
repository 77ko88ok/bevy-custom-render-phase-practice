**bevy_ecs > world > entity_access > except > EntityMutExcept**

# Module: world::entity_access::except::EntityMutExcept

## Contents

**Functions**

- [`contains`](#contains) - Returns `true` if the current entity has a component of type `T`.
- [`contains_id`](#contains_id) - Returns `true` if the current entity has a component identified by `component_id`.
- [`contains_type_id`](#contains_type_id) - Returns `true` if the current entity has a component with the type identified by `type_id`.
- [`get`](#get) - Gets access to the component of type `C` for the current entity. Returns
- [`get_mut`](#get_mut) - Gets mutable access to the component of type `C` for the current entity.

---

## bevy_ecs::world::entity_access::except::EntityMutExcept::contains

*Function*

Returns `true` if the current entity has a component of type `T`.
Otherwise, this returns `false`.

## Notes

If you do not know the concrete type of a component, consider using
[`Self::contains_id`] or [`Self::contains_type_id`].

```rust
fn contains<T>(self: &Self) -> bool
```



## bevy_ecs::world::entity_access::except::EntityMutExcept::contains_id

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



## bevy_ecs::world::entity_access::except::EntityMutExcept::contains_type_id

*Function*

Returns `true` if the current entity has a component with the type identified by `type_id`.
Otherwise, this returns false.

## Notes

- If you know the concrete type of the component, you should prefer [`Self::contains`].
- If you have a [`ComponentId`] instead of a [`TypeId`], consider using [`Self::contains_id`].

```rust
fn contains_type_id(self: &Self, type_id: TypeId) -> bool
```



## bevy_ecs::world::entity_access::except::EntityMutExcept::get

*Function*

Gets access to the component of type `C` for the current entity. Returns
`None` if the component doesn't have a component of that type or if the
type is one of the excluded components.

```rust
fn get<C>(self: &Self) -> Option<&C>
```



## bevy_ecs::world::entity_access::except::EntityMutExcept::get_mut

*Function*

Gets mutable access to the component of type `C` for the current entity.
Returns `None` if the component doesn't have a component of that type or
if the type is one of the excluded components.

```rust
fn get_mut<C>(self: & mut Self) -> Option<Mut<C>>
```



