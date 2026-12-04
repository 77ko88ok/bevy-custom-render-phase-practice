**bevy_ecs > world > entity_access > entity_mut > EntityMut**

# Module: world::entity_access::entity_mut::EntityMut

## Contents

**Functions**

- [`contains`](#contains) - Returns `true` if the current entity has a component of type `T`.
- [`contains_id`](#contains_id) - Returns `true` if the current entity has a component identified by `component_id`.
- [`contains_type_id`](#contains_type_id) - Returns `true` if the current entity has a component with the type identified by `type_id`.
- [`get`](#get) - Gets access to the component of type `T` for the current entity.
- [`get_components_mut`](#get_components_mut) - Returns components for the current entity that match the query `Q`.
- [`get_components_mut_unchecked`](#get_components_mut_unchecked) - Returns components for the current entity that match the query `Q`,
- [`get_mut`](#get_mut) - Gets mutable access to the component of type `T` for the current entity.
- [`get_mut_assume_mutable`](#get_mut_assume_mutable) - Gets mutable access to the component of type `T` for the current entity.
- [`get_mut_assume_mutable_by_id`](#get_mut_assume_mutable_by_id) - Returns untyped mutable reference(s) to component(s) for
- [`get_mut_by_id`](#get_mut_by_id) - Returns untyped mutable reference(s) to component(s) for
- [`into_borrow`](#into_borrow) - Consumes `self` and gets access to the component of type `T` with the
- [`into_components_mut`](#into_components_mut) - Consumes self and returns components for the current entity that match the query `Q` for the world lifetime `'w`,
- [`into_components_mut_unchecked`](#into_components_mut_unchecked) - Consumes self and returns components for the current entity that match the query `Q` for the world lifetime `'w`,
- [`into_mut`](#into_mut) - Consumes self and gets mutable access to the component of type `T`
- [`into_mut_assume_mutable`](#into_mut_assume_mutable) - Gets mutable access to the component of type `T` for the current entity.

---

## bevy_ecs::world::entity_access::entity_mut::EntityMut::contains

*Function*

Returns `true` if the current entity has a component of type `T`.
Otherwise, this returns `false`.

## Notes

If you do not know the concrete type of a component, consider using
[`Self::contains_id`] or [`Self::contains_type_id`].

```rust
fn contains<T>(self: &Self) -> bool
```



## bevy_ecs::world::entity_access::entity_mut::EntityMut::contains_id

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



## bevy_ecs::world::entity_access::entity_mut::EntityMut::contains_type_id

*Function*

Returns `true` if the current entity has a component with the type identified by `type_id`.
Otherwise, this returns false.

## Notes

- If you know the concrete type of the component, you should prefer [`Self::contains`].
- If you have a [`ComponentId`] instead of a [`TypeId`], consider using [`Self::contains_id`].

```rust
fn contains_type_id(self: &Self, type_id: TypeId) -> bool
```



## bevy_ecs::world::entity_access::entity_mut::EntityMut::get

*Function*

Gets access to the component of type `T` for the current entity.
Returns `None` if the entity does not have a component of type `T`.

```rust
fn get<T>(self: &Self) -> Option<&T>
```



## bevy_ecs::world::entity_access::entity_mut::EntityMut::get_components_mut

*Function*

Returns components for the current entity that match the query `Q`.
In the case of conflicting [`QueryData`](crate::query::QueryData), unregistered components, or missing components,
this will return a [`QueryAccessError`]

# Example

```
# use bevy_ecs::prelude::*;
#
#[derive(Component)]
struct X(usize);
#[derive(Component)]
struct Y(usize);

# let mut world = World::default();
let mut entity = world.spawn((X(0), Y(0))).into_mutable();
// Get mutable access to two components at once
// SAFETY: X and Y are different components
let (mut x, mut y) = entity.get_components_mut::<(&mut X, &mut Y)>().unwrap();
```

Note that this does an O(n^2) check that the [`QueryData`](crate::query::QueryData) does not conflict. If performance is a
consideration you should use [`Self::get_components_mut_unchecked`] instead.

```rust
fn get_components_mut<Q>(self: & mut Self) -> Result<<Q as >::Item, QueryAccessError>
```



## bevy_ecs::world::entity_access::entity_mut::EntityMut::get_components_mut_unchecked

*Function*

Returns components for the current entity that match the query `Q`,
or [`QueryAccessError`] if the entity does not have the components required by the query `Q`.

# Safety
It is the caller's responsibility to ensure that
the `QueryData` does not provide aliasing mutable references to the same component.

# Example

```
# use bevy_ecs::prelude::*;
#
#[derive(Component)]
struct X(usize);
#[derive(Component)]
struct Y(usize);

# let mut world = World::default();
let mut entity = world.spawn((X(0), Y(0))).into_mutable();
// Get mutable access to two components at once
// SAFETY: X and Y are different components
let (mut x, mut y) =
    unsafe { entity.get_components_mut_unchecked::<(&mut X, &mut Y)>() }.unwrap();
*x = X(1);
*y = Y(1);
// This would trigger undefined behavior, as the `&mut X`s would alias:
// entity.get_components_mut_unchecked::<(&mut X, &mut X)>();
```

# See also

- [`Self::get_components_mut`] for the safe version that performs aliasing checks

```rust
fn get_components_mut_unchecked<Q>(self: & mut Self) -> Result<<Q as >::Item, QueryAccessError>
```



## bevy_ecs::world::entity_access::entity_mut::EntityMut::get_mut

*Function*

Gets mutable access to the component of type `T` for the current entity.
Returns `None` if the entity does not have a component of type `T`.

```rust
fn get_mut<T>(self: & mut Self) -> Option<Mut<T>>
```



## bevy_ecs::world::entity_access::entity_mut::EntityMut::get_mut_assume_mutable

*Function*

Gets mutable access to the component of type `T` for the current entity.
Returns `None` if the entity does not have a component of type `T`.

# Safety

- `T` must be a mutable component

```rust
fn get_mut_assume_mutable<T>(self: & mut Self) -> Option<Mut<T>>
```



## bevy_ecs::world::entity_access::entity_mut::EntityMut::get_mut_assume_mutable_by_id

*Function*

Returns untyped mutable reference(s) to component(s) for
the current entity, based on the given [`ComponentId`]s.
Assumes the given [`ComponentId`]s refer to mutable components.

**You should prefer to use the typed API [`EntityMut::get_mut_assume_mutable`] where
possible and only use this in cases where the actual component types
are not known at compile time.**

Unlike [`EntityMut::get_mut_assume_mutable`], this returns untyped reference(s) to
component(s), and it's the job of the caller to ensure the correct
type(s) are dereferenced (if necessary).

# Errors

- Returns [`EntityComponentError::MissingComponent`] if the entity does
  not have a component.
- Returns [`EntityComponentError::AliasedMutability`] if a component
  is requested multiple times.

# Safety
It is the callers responsibility to ensure that
- the provided [`ComponentId`]s must refer to mutable components.

```rust
fn get_mut_assume_mutable_by_id<F>(self: & mut Self, component_ids: F) -> Result<<F as >::Mut, EntityComponentError>
```



## bevy_ecs::world::entity_access::entity_mut::EntityMut::get_mut_by_id

*Function*

Returns untyped mutable reference(s) to component(s) for
the current entity, based on the given [`ComponentId`]s.

**You should prefer to use the typed API [`EntityMut::get_mut`] where
possible and only use this in cases where the actual component types
are not known at compile time.**

Unlike [`EntityMut::get_mut`], this returns untyped reference(s) to
component(s), and it's the job of the caller to ensure the correct
type(s) are dereferenced (if necessary).

# Errors

- Returns [`EntityComponentError::MissingComponent`] if the entity does
  not have a component.
- Returns [`EntityComponentError::AliasedMutability`] if a component
  is requested multiple times.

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
let mut entity_mut = world.entity_mut(entity);
let mut ptr = entity_mut.get_mut_by_id(component_id)
#   .unwrap();
# assert_eq!(unsafe { ptr.as_mut().deref_mut::<Foo>() }, &mut Foo(42));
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
let mut entity_mut = world.entity_mut(entity);
let Ok([mut x_ptr, mut y_ptr]) = entity_mut.get_mut_by_id([x_id, y_id]) else {
    // Up to you to handle if a component is missing from the entity.
#   unreachable!();
};
# assert_eq!((unsafe { x_ptr.as_mut().deref_mut::<X>() }, unsafe { y_ptr.as_mut().deref_mut::<Y>() }), (&mut X(42), &mut Y(10)));
```

## Slice of [`ComponentId`]s

```
# use bevy_ecs::{prelude::*, component::ComponentId, change_detection::MutUntyped};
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
let mut entity_mut = world.entity_mut(entity);
let ptrs = entity_mut.get_mut_by_id(&[x_id, y_id] as &[ComponentId])
#   .unwrap();
# let [mut x_ptr, mut y_ptr]: [MutUntyped; 2] = ptrs.try_into().unwrap();
# assert_eq!((unsafe { x_ptr.as_mut().deref_mut::<X>() }, unsafe { y_ptr.as_mut().deref_mut::<Y>() }), (&mut X(42), &mut Y(10)));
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

// Then, get the components by ID. You'll receive a `HashMap` of ptrs.
let mut entity_mut = world.entity_mut(entity);
let mut ptrs = entity_mut.get_mut_by_id(&HashSet::from_iter([x_id, y_id]))
#   .unwrap();
# let [Some(mut x_ptr), Some(mut y_ptr)] = ptrs.get_many_mut([&x_id, &y_id]) else { unreachable!() };
# assert_eq!((unsafe { x_ptr.as_mut().deref_mut::<X>() }, unsafe { y_ptr.as_mut().deref_mut::<Y>() }), (&mut X(42), &mut Y(10)));
```

```rust
fn get_mut_by_id<F>(self: & mut Self, component_ids: F) -> Result<<F as >::Mut, EntityComponentError>
```



## bevy_ecs::world::entity_access::entity_mut::EntityMut::into_borrow

*Function*

Consumes `self` and gets access to the component of type `T` with the
world `'w` lifetime for the current entity.

Returns `None` if the entity does not have a component of type `T`.

```rust
fn into_borrow<T>(self: Self) -> Option<&'w T>
```



## bevy_ecs::world::entity_access::entity_mut::EntityMut::into_components_mut

*Function*

Consumes self and returns components for the current entity that match the query `Q` for the world lifetime `'w`,
or [`QueryAccessError`] if the entity does not have the components required by the query `Q`.

The checks for aliasing mutable references may be expensive.
If performance is a concern, consider making multiple calls to [`Self::get_mut`].
If that is not possible, consider using [`Self::into_components_mut_unchecked`] to skip the checks.

# Panics

If the `QueryData` provides aliasing mutable references to the same component.

# Example

```
# use bevy_ecs::prelude::*;
#
#[derive(Component)]
struct X(usize);
#[derive(Component)]
struct Y(usize);

# let mut world = World::default();
let mut entity = world.spawn((X(0), Y(0))).into_mutable();
// Get mutable access to two components at once
let (mut x, mut y) = entity.into_components_mut::<(&mut X, &mut Y)>().unwrap();
*x = X(1);
*y = Y(1);
```

```should_panic
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct X(usize);
#
# let mut world = World::default();
let mut entity = world.spawn((X(0))).into_mutable();
// This panics, as the `&mut X`s would alias:
entity.into_components_mut::<(&mut X, &mut X)>();
```

```rust
fn into_components_mut<Q>(self: Self) -> Result<<Q as >::Item, QueryAccessError>
```



## bevy_ecs::world::entity_access::entity_mut::EntityMut::into_components_mut_unchecked

*Function*

Consumes self and returns components for the current entity that match the query `Q` for the world lifetime `'w`,
or [`QueryAccessError`] if the entity does not have the components required by the query `Q`.

# Safety
It is the caller's responsibility to ensure that
the `QueryData` does not provide aliasing mutable references to the same component.

# Example

```
# use bevy_ecs::prelude::*;
#
#[derive(Component)]
struct X(usize);
#[derive(Component)]
struct Y(usize);

# let mut world = World::default();
let mut entity = world.spawn((X(0), Y(0))).into_mutable();
// Get mutable access to two components at once
// SAFETY: X and Y are different components
let (mut x, mut y) =
    unsafe { entity.into_components_mut_unchecked::<(&mut X, &mut Y)>() }.unwrap();
*x = X(1);
*y = Y(1);
// This would trigger undefined behavior, as the `&mut X`s would alias:
// entity.into_components_mut_unchecked::<(&mut X, &mut X)>();
```

# See also

- [`Self::into_components_mut`] for the safe version that performs aliasing checks

```rust
fn into_components_mut_unchecked<Q>(self: Self) -> Result<<Q as >::Item, QueryAccessError>
```



## bevy_ecs::world::entity_access::entity_mut::EntityMut::into_mut

*Function*

Consumes self and gets mutable access to the component of type `T`
with the world `'w` lifetime for the current entity.
Returns `None` if the entity does not have a component of type `T`.

```rust
fn into_mut<T>(self: Self) -> Option<Mut<'w, T>>
```



## bevy_ecs::world::entity_access::entity_mut::EntityMut::into_mut_assume_mutable

*Function*

Gets mutable access to the component of type `T` for the current entity.
Returns `None` if the entity does not have a component of type `T`.

# Safety

- `T` must be a mutable component

```rust
fn into_mut_assume_mutable<T>(self: Self) -> Option<Mut<'w, T>>
```



