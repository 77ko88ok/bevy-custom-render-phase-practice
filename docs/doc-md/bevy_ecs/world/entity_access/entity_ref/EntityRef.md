**bevy_ecs > world > entity_access > entity_ref > EntityRef**

# Module: world::entity_access::entity_ref::EntityRef

## Contents

**Functions**

- [`contains`](#contains) - Returns `true` if the current entity has a component of type `T`.
- [`contains_id`](#contains_id) - Returns `true` if the current entity has a component identified by `component_id`.
- [`contains_type_id`](#contains_type_id) - Returns `true` if the current entity has a component with the type identified by `type_id`.
- [`get`](#get) - Gets access to the component of type `T` for the current entity.
- [`get_by_id`](#get_by_id) - Returns untyped read-only reference(s) to component(s) for the
- [`get_change_ticks`](#get_change_ticks) - Retrieves the change ticks for the given component. This can be useful for implementing change
- [`get_components`](#get_components) - Returns read-only components for the current entity that match the query `Q`,

---

## bevy_ecs::world::entity_access::entity_ref::EntityRef::contains

*Function*

Returns `true` if the current entity has a component of type `T`.
Otherwise, this returns `false`.

## Notes

If you do not know the concrete type of a component, consider using
[`Self::contains_id`] or [`Self::contains_type_id`].

```rust
fn contains<T>(self: &Self) -> bool
```



## bevy_ecs::world::entity_access::entity_ref::EntityRef::contains_id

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



## bevy_ecs::world::entity_access::entity_ref::EntityRef::contains_type_id

*Function*

Returns `true` if the current entity has a component with the type identified by `type_id`.
Otherwise, this returns false.

## Notes

- If you know the concrete type of the component, you should prefer [`Self::contains`].
- If you have a [`ComponentId`] instead of a [`TypeId`], consider using [`Self::contains_id`].

```rust
fn contains_type_id(self: &Self, type_id: TypeId) -> bool
```



## bevy_ecs::world::entity_access::entity_ref::EntityRef::get

*Function*

Gets access to the component of type `T` for the current entity.
Returns `None` if the entity does not have a component of type `T`.

```rust
fn get<T>(self: &Self) -> Option<&'w T>
```



## bevy_ecs::world::entity_access::entity_ref::EntityRef::get_by_id

*Function*

Returns untyped read-only reference(s) to component(s) for the
current entity, based on the given [`ComponentId`]s.

**You should prefer to use the typed API [`EntityRef::get`] where
possible and only use this in cases where the actual component types
are not known at compile time.**

Unlike [`EntityRef::get`], this returns untyped reference(s) to
component(s), and it's the job of the caller to ensure the correct
type(s) are dereferenced (if necessary).

# Errors

Returns [`EntityComponentError::MissingComponent`] if the entity does
not have a component.

# Examples

## Single [`ComponentId`]

```
# use bevy_ecs::prelude::*;
#
# #[derive(Component, PartialEq, Debug)]
# pub struct Foo(i32);
# let mut world = World::new();
let entity = world.spawn(Foo(42)).id();

// Grab the component ID for `Foo` in whatever way you like.
let component_id = world.register_component::<Foo>();

// Then, get the component by ID.
let ptr = world.entity(entity).get_by_id(component_id);
# assert_eq!(unsafe { ptr.unwrap().deref::<Foo>() }, &Foo(42));
```

## Array of [`ComponentId`]s

```
# use bevy_ecs::prelude::*;
#
# #[derive(Component, PartialEq, Debug)]
# pub struct X(i32);
# #[derive(Component, PartialEq, Debug)]
# pub struct Y(i32);
# let mut world = World::new();
let entity = world.spawn((X(42), Y(10))).id();

// Grab the component IDs for `X` and `Y` in whatever way you like.
let x_id = world.register_component::<X>();
let y_id = world.register_component::<Y>();

// Then, get the components by ID. You'll receive a same-sized array.
let Ok([x_ptr, y_ptr]) = world.entity(entity).get_by_id([x_id, y_id]) else {
    // Up to you to handle if a component is missing from the entity.
#   unreachable!();
};
# assert_eq!((unsafe { x_ptr.deref::<X>() }, unsafe { y_ptr.deref::<Y>() }), (&X(42), &Y(10)));
```

## Slice of [`ComponentId`]s

```
# use bevy_ecs::{prelude::*, component::ComponentId};
#
# #[derive(Component, PartialEq, Debug)]
# pub struct X(i32);
# #[derive(Component, PartialEq, Debug)]
# pub struct Y(i32);
# let mut world = World::new();
let entity = world.spawn((X(42), Y(10))).id();

// Grab the component IDs for `X` and `Y` in whatever way you like.
let x_id = world.register_component::<X>();
let y_id = world.register_component::<Y>();

// Then, get the components by ID. You'll receive a vec of ptrs.
let ptrs = world.entity(entity).get_by_id(&[x_id, y_id] as &[ComponentId]);
# let ptrs = ptrs.unwrap();
# assert_eq!((unsafe { ptrs[0].deref::<X>() }, unsafe { ptrs[1].deref::<Y>() }), (&X(42), &Y(10)));
```

## `HashSet` of [`ComponentId`]s

```
# use bevy_platform::collections::HashSet;
# use bevy_ecs::{prelude::*, component::ComponentId};
#
# #[derive(Component, PartialEq, Debug)]
# pub struct X(i32);
# #[derive(Component, PartialEq, Debug)]
# pub struct Y(i32);
# let mut world = World::new();
let entity = world.spawn((X(42), Y(10))).id();

// Grab the component IDs for `X` and `Y` in whatever way you like.
let x_id = world.register_component::<X>();
let y_id = world.register_component::<Y>();

// Then, get the components by ID. You'll receive a vec of ptrs.
let ptrs = world.entity(entity).get_by_id(&HashSet::from_iter([x_id, y_id]));
# let ptrs = ptrs.unwrap();
# assert_eq!((unsafe { ptrs[&x_id].deref::<X>() }, unsafe { ptrs[&y_id].deref::<Y>() }), (&X(42), &Y(10)));
```

```rust
fn get_by_id<F>(self: &Self, component_ids: F) -> Result<<F as >::Ref, EntityComponentError>
```



## bevy_ecs::world::entity_access::entity_ref::EntityRef::get_change_ticks

*Function*

Retrieves the change ticks for the given component. This can be useful for implementing change
detection in custom runtimes.

```rust
fn get_change_ticks<T>(self: &Self) -> Option<ComponentTicks>
```



## bevy_ecs::world::entity_access::entity_ref::EntityRef::get_components

*Function*

Returns read-only components for the current entity that match the query `Q`,
or `None` if the entity does not have the components required by the query `Q`.

```rust
fn get_components<Q>(self: &Self) -> Result<<Q as >::Item, QueryAccessError>
```



