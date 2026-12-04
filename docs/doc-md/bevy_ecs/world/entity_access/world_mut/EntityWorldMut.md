**bevy_ecs > world > entity_access > world_mut > EntityWorldMut**

# Module: world::entity_access::world_mut::EntityWorldMut

## Contents

**Functions**

- [`add_one_related`](#add_one_related) - Relates the given entity to this with the relation `R`.
- [`add_related`](#add_related) - Relates the given entities to this entity with the relation `R`.
- [`clone_and_spawn_with_opt_in`](#clone_and_spawn_with_opt_in) - Spawns a clone of this entity and allows configuring cloning behavior
- [`clone_and_spawn_with_opt_out`](#clone_and_spawn_with_opt_out) - Spawns a clone of this entity and allows configuring cloning behavior
- [`contains`](#contains) - Returns `true` if the current entity has a component of type `T`.
- [`contains_id`](#contains_id) - Returns `true` if the current entity has a component identified by `component_id`.
- [`contains_type_id`](#contains_type_id) - Returns `true` if the current entity has a component with the type identified by `type_id`.
- [`despawn_children`](#despawn_children) - Despawns the children of this entity.
- [`despawn_related`](#despawn_related) - Despawns entities that relate to this one via the given [`RelationshipTarget`].
- [`detach_all_related`](#detach_all_related) - Removes the relation `R` between this entity and all its related entities.
- [`entry`](#entry) - Gets an Entry into the world for this entity and component for in-place manipulation.
- [`flush`](#flush) - Ensures any commands triggered by the actions of Self are applied, equivalent to [`World::flush`]
- [`get`](#get) - Gets access to the component of type `T` for the current entity.
- [`get_change_ticks`](#get_change_ticks) - Retrieves the change ticks for the given component. This can be useful for implementing change
- [`get_components_mut`](#get_components_mut) - Returns components for the current entity that match the query `Q`.
- [`get_components_mut_unchecked`](#get_components_mut_unchecked) - Returns components for the current entity that match the query `Q`,
- [`get_mut`](#get_mut) - Gets mutable access to the component of type `T` for the current entity.
- [`get_mut_assume_mutable`](#get_mut_assume_mutable) - Gets mutable access to the component of type `T` for the current entity.
- [`get_resource`](#get_resource) - Gets a reference to the resource of the given type if it exists
- [`id`](#id) - Returns the [ID](Entity) of the current entity.
- [`insert`](#insert) - Adds a [`Bundle`] of components to the entity.
- [`insert_by_id`](#insert_by_id) - Inserts a dynamic [`Component`] into the entity.
- [`insert_reflect`](#insert_reflect) - Adds the given boxed reflect component or bundle to the entity using the reflection data in
- [`insert_related`](#insert_related) - Relates the given entities to this entity with the relation `R`, starting at this particular index.
- [`into_borrow`](#into_borrow) - Consumes `self` and gets access to the component of type `T` with
- [`into_components_mut`](#into_components_mut) - Consumes self and returns components for the current entity that match the query `Q` for the world lifetime `'w`,
- [`into_components_mut_unchecked`](#into_components_mut_unchecked) - Consumes self and returns components for the current entity that match the query `Q` for the world lifetime `'w`,
- [`into_mut`](#into_mut) - Consumes `self` and gets mutable access to the component of type `T`
- [`into_mut_assume_mutable`](#into_mut_assume_mutable) - Consumes `self` and gets mutable access to the component of type `T`
- [`into_world_mut`](#into_world_mut) - Returns this entity's [`World`], consuming itself.
- [`is_despawned`](#is_despawned) - Returns if the entity has been despawned.
- [`is_spawned`](#is_spawned) - Returns if the entity is spawned or not.
- [`modify_component`](#modify_component) - Temporarily removes a [`Component`] `T` from this [`Entity`] and runs the
- [`observe`](#observe) - Creates an [`Observer`](crate::observer::Observer) watching for an [`EntityEvent`] of type `E` whose [`EntityEvent::event_target`]
- [`remove`](#remove) - Removes any components in the [`Bundle`] from the entity.
- [`remove_reflect`](#remove_reflect) - Removes from the entity the component or bundle with the given type path registered in [`AppTypeRegistry`].
- [`replace_related`](#replace_related) - Replaces all the related entities with a new set of entities.
- [`replace_related_with_difference`](#replace_related_with_difference) - Replaces all the related entities with a new set of entities.
- [`take`](#take) - Removes all components in the [`Bundle`] from the entity and returns their previous values.
- [`take_reflect`](#take_reflect) - Takes from the entity the component or bundle with the given type path registered in [`AppTypeRegistry`].
- [`trigger`](#trigger) - Passes the current entity into the given function, and triggers the [`EntityEvent`] returned by that function.
- [`try_resource_scope`](#try_resource_scope) - Temporarily removes the requested resource from the [`World`] if it exists, runs custom user code,
- [`with_children`](#with_children) - Spawns children of this entity (with a [`ChildOf`] relationship) by taking a function that operates on a [`ChildSpawner`].
- [`with_related`](#with_related) - Spawns an entity related to this entity (with the `R` relationship) by taking a bundle
- [`world_mut`](#world_mut) - Returns this entity's world.
- [`world_scope`](#world_scope) - Gives mutable access to this entity's [`World`] in a temporary scope.

---

## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::add_one_related

*Function*

Relates the given entity to this with the relation `R`.

See [`add_related`](Self::add_related) if you want to relate more than one entity.

```rust
fn add_one_related<R>(self: & mut Self, entity: Entity) -> & mut Self
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::add_related

*Function*

Relates the given entities to this entity with the relation `R`.

See [`add_one_related`](Self::add_one_related) if you want relate only one entity.

```rust
fn add_related<R>(self: & mut Self, related: &[Entity]) -> & mut Self
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::clone_and_spawn_with_opt_in

*Function*

Spawns a clone of this entity and allows configuring cloning behavior
using [`EntityClonerBuilder`], returning the [`Entity`] of the clone.

The clone will receive only the components of the original that implement
[`Clone`] or [`Reflect`](bevy_reflect::Reflect) and are
[allowed](EntityClonerBuilder::allow) in the `config`.

# Example

```
# use bevy_ecs::prelude::*;
# let mut world = World::new();
# let entity = world.spawn((ComponentA, ComponentB)).id();
# #[derive(Component, Clone, PartialEq, Debug)]
# struct ComponentA;
# #[derive(Component, Clone, PartialEq, Debug)]
# struct ComponentB;
// Create a clone of an entity but only with ComponentA.
let entity_clone = world.entity_mut(entity).clone_and_spawn_with_opt_in(|builder| {
    builder.allow::<ComponentA>();
});
# assert_eq!(world.get::<ComponentA>(entity_clone), Some(&ComponentA));
# assert_eq!(world.get::<ComponentB>(entity_clone), None);
```

See [`EntityClonerBuilder<OptIn>`] for more options.

# Panics

If this entity has been despawned while this `EntityWorldMut` is still alive.

```rust
fn clone_and_spawn_with_opt_in<impl FnOnce(&mut EntityClonerBuilder<OptIn>) + Send + Sync + 'static>(self: & mut Self, config: impl Trait) -> Entity
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::clone_and_spawn_with_opt_out

*Function*

Spawns a clone of this entity and allows configuring cloning behavior
using [`EntityClonerBuilder`], returning the [`Entity`] of the clone.

The clone will receive all the components of the original that implement
[`Clone`] or [`Reflect`](bevy_reflect::Reflect) except those that are
[denied](EntityClonerBuilder::deny) in the `config`.

# Example

```
# use bevy_ecs::prelude::*;
# let mut world = World::new();
# let entity = world.spawn((ComponentA, ComponentB)).id();
# #[derive(Component, Clone, PartialEq, Debug)]
# struct ComponentA;
# #[derive(Component, Clone, PartialEq, Debug)]
# struct ComponentB;
// Create a clone of an entity but without ComponentA.
let entity_clone = world.entity_mut(entity).clone_and_spawn_with_opt_out(|builder| {
    builder.deny::<ComponentA>();
});
# assert_eq!(world.get::<ComponentA>(entity_clone), None);
# assert_eq!(world.get::<ComponentB>(entity_clone), Some(&ComponentB));
```

See [`EntityClonerBuilder<OptOut>`] for more options.

# Panics

If this entity has been despawned while this `EntityWorldMut` is still alive.

```rust
fn clone_and_spawn_with_opt_out<impl FnOnce(&mut EntityClonerBuilder<OptOut>) + Send + Sync + 'static>(self: & mut Self, config: impl Trait) -> Entity
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::contains

*Function*

Returns `true` if the current entity has a component of type `T`.
Otherwise, this returns `false`.

## Notes

If you do not know the concrete type of a component, consider using
[`Self::contains_id`] or [`Self::contains_type_id`].

# Panics

If the entity has been despawned while this `EntityWorldMut` is still alive.

```rust
fn contains<T>(self: &Self) -> bool
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::contains_id

*Function*

Returns `true` if the current entity has a component identified by `component_id`.
Otherwise, this returns false.

## Notes

- If you know the concrete type of the component, you should prefer [`Self::contains`].
- If you know the component's [`TypeId`] but not its [`ComponentId`], consider using
  [`Self::contains_type_id`].

# Panics

If the entity has been despawned while this `EntityWorldMut` is still alive.

```rust
fn contains_id(self: &Self, component_id: ComponentId) -> bool
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::contains_type_id

*Function*

Returns `true` if the current entity has a component with the type identified by `type_id`.
Otherwise, this returns false.

## Notes

- If you know the concrete type of the component, you should prefer [`Self::contains`].
- If you have a [`ComponentId`] instead of a [`TypeId`], consider using [`Self::contains_id`].

# Panics

If the entity has been despawned while this `EntityWorldMut` is still alive.

```rust
fn contains_type_id(self: &Self, type_id: TypeId) -> bool
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::despawn_children

*Function*

Despawns the children of this entity.
This entity will not be despawned.

This is a specialization of [`despawn_related`](EntityWorldMut::despawn_related), a more general method for despawning via relationships.

```rust
fn despawn_children(self: & mut Self) -> & mut Self
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::despawn_related

*Function*

Despawns entities that relate to this one via the given [`RelationshipTarget`].
This entity will not be despawned.

```rust
fn despawn_related<S>(self: & mut Self) -> & mut Self
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::detach_all_related

*Function*

Removes the relation `R` between this entity and all its related entities.

```rust
fn detach_all_related<R>(self: & mut Self) -> & mut Self
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::entry

*Function*

Gets an Entry into the world for this entity and component for in-place manipulation.

The type parameter specifies which component to get.

# Examples

```
# use bevy_ecs::prelude::*;
#[derive(Component, Default, Clone, Copy, Debug, PartialEq)]
struct Comp(u32);

# let mut world = World::new();
let mut entity = world.spawn_empty();
entity.entry().or_insert_with(|| Comp(4));
# let entity_id = entity.id();
assert_eq!(world.query::<&Comp>().single(&world).unwrap().0, 4);

# let mut entity = world.get_entity_mut(entity_id).unwrap();
entity.entry::<Comp>().and_modify(|mut c| c.0 += 1);
assert_eq!(world.query::<&Comp>().single(&world).unwrap().0, 5);
```

# Panics

If the entity has been despawned while this `EntityWorldMut` is still alive.

```rust
fn entry<'a, T>(self: &'a  mut Self) -> ComponentEntry<'w, 'a, T>
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::flush

*Function*

Ensures any commands triggered by the actions of Self are applied, equivalent to [`World::flush`]

```rust
fn flush(self: Self) -> Entity
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::get

*Function*

Gets access to the component of type `T` for the current entity.
Returns `None` if the entity does not have a component of type `T`.

# Panics

If the entity has been despawned while this `EntityWorldMut` is still alive.

```rust
fn get<T>(self: &Self) -> Option<&T>
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::get_change_ticks

*Function*

Retrieves the change ticks for the given component. This can be useful for implementing change
detection in custom runtimes.

# Panics

If the entity has been despawned while this `EntityWorldMut` is still alive.

```rust
fn get_change_ticks<T>(self: &Self) -> Option<ComponentTicks>
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::get_components_mut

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



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::get_components_mut_unchecked

*Function*

Returns components for the current entity that match the query `Q`,
or `None` if the entity does not have the components required by the query `Q`.

# Example

```
# use bevy_ecs::prelude::*;
#
#[derive(Component)]
struct X(usize);
#[derive(Component)]
struct Y(usize);

# let mut world = World::default();
let mut entity = world.spawn((X(0), Y(0)));
// Get mutable access to two components at once
// SAFETY: X and Y are different components
let (mut x, mut y) =
    unsafe { entity.get_components_mut_unchecked::<(&mut X, &mut Y)>() }.unwrap();
*x = X(1);
*y = Y(1);
// This would trigger undefined behavior, as the `&mut X`s would alias:
// entity.get_components_mut_unchecked::<(&mut X, &mut X)>();
```

# Safety
It is the caller's responsibility to ensure that
the `QueryData` does not provide aliasing mutable references to the same component.

/// # See also

- [`Self::get_components_mut`] for the safe version that performs aliasing checks

```rust
fn get_components_mut_unchecked<Q>(self: & mut Self) -> Result<<Q as >::Item, QueryAccessError>
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::get_mut

*Function*

Gets mutable access to the component of type `T` for the current entity.
Returns `None` if the entity does not have a component of type `T`.

# Panics

If the entity has been despawned while this `EntityWorldMut` is still alive.

```rust
fn get_mut<T>(self: & mut Self) -> Option<Mut<T>>
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::get_mut_assume_mutable

*Function*

Gets mutable access to the component of type `T` for the current entity.
Returns `None` if the entity does not have a component of type `T`.

# Safety

- `T` must be a mutable component

```rust
fn get_mut_assume_mutable<T>(self: & mut Self) -> Option<Mut<T>>
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::get_resource

*Function*

Gets a reference to the resource of the given type if it exists

```rust
fn get_resource<R>(self: &Self) -> Option<&R>
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::id

*Function*

Returns the [ID](Entity) of the current entity.

```rust
fn id(self: &Self) -> Entity
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::insert

*Function*

Adds a [`Bundle`] of components to the entity.

This will overwrite any previous value(s) of the same component type.

# Panics

If the entity has been despawned while this `EntityWorldMut` is still alive.

```rust
fn insert<T>(self: & mut Self, bundle: T) -> & mut Self
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::insert_by_id

*Function*

Inserts a dynamic [`Component`] into the entity.

This will overwrite any previous value(s) of the same component type.

You should prefer to use the typed API [`EntityWorldMut::insert`] where possible.

# Safety

- [`ComponentId`] must be from the same world as [`EntityWorldMut`]
- [`OwningPtr`] must be a valid reference to the type represented by [`ComponentId`]

# Panics

If the entity has been despawned while this `EntityWorldMut` is still alive.

```rust
fn insert_by_id(self: & mut Self, component_id: ComponentId, component: OwningPtr) -> & mut Self
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::insert_reflect

*Function*

Adds the given boxed reflect component or bundle to the entity using the reflection data in
[`AppTypeRegistry`].

This will overwrite any previous component(s) of the same type.

# Panics

- If the entity has been despawned while this `EntityWorldMut` is still alive.
- If [`AppTypeRegistry`] does not have the reflection data for the given
  [`Component`](crate::component::Component) or [`Bundle`](crate::bundle::Bundle).
- If the component or bundle data is invalid. See [`PartialReflect::apply`] for further details.
- If [`AppTypeRegistry`] is not present in the [`World`](crate::world::World).

# Note

Prefer to use the typed [`EntityWorldMut::insert`] if possible. Adding a reflected component
is much slower.

```rust
fn insert_reflect(self: & mut Self, component: Box<dyn PartialReflect>) -> & mut Self
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::insert_related

*Function*

Relates the given entities to this entity with the relation `R`, starting at this particular index.

If the `related` has duplicates, a related entity will take the index of its last occurrence in `related`.
If the indices go out of bounds, they will be clamped into bounds.
This will not re-order existing related entities unless they are in `related`.

# Example

```
use bevy_ecs::prelude::*;

let mut world = World::new();
let e0 = world.spawn_empty().id();
let e1 = world.spawn_empty().id();
let e2 = world.spawn_empty().id();
let e3 = world.spawn_empty().id();
let e4 = world.spawn_empty().id();

let mut main_entity = world.spawn_empty();
main_entity.add_related::<ChildOf>(&[e0, e1, e2, e2]);
main_entity.insert_related::<ChildOf>(1, &[e0, e3, e4, e4]);
let main_id = main_entity.id();

let relationship_source = main_entity.get::<Children>().unwrap().collection();
assert_eq!(relationship_source, &[e1, e0, e3, e2, e4]);
```

```rust
fn insert_related<R>(self: & mut Self, index: usize, related: &[Entity]) -> & mut Self
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::into_borrow

*Function*

Consumes `self` and gets access to the component of type `T` with
the world `'w` lifetime for the current entity.
Returns `None` if the entity does not have a component of type `T`.

# Panics

If the entity has been despawned while this `EntityWorldMut` is still alive.

```rust
fn into_borrow<T>(self: Self) -> Option<&'w T>
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::into_components_mut

*Function*

Consumes self and returns components for the current entity that match the query `Q` for the world lifetime `'w`,
or `None` if the entity does not have the components required by the query `Q`.

The checks for aliasing mutable references may be expensive.
If performance is a concern, consider making multiple calls to [`Self::get_mut`].
If that is not possible, consider using [`Self::into_components_mut_unchecked`] to skip the checks.

# Panics

- If the `QueryData` provides aliasing mutable references to the same component.
- If the entity has been despawned while this `EntityWorldMut` is still alive.

# Example

```
# use bevy_ecs::prelude::*;
#
#[derive(Component)]
struct X(usize);
#[derive(Component)]
struct Y(usize);

# let mut world = World::default();
let mut entity = world.spawn((X(0), Y(0)));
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
let mut entity = world.spawn((X(0)));
// This panics, as the `&mut X`s would alias:
entity.into_components_mut::<(&mut X, &mut X)>();
```

```rust
fn into_components_mut<Q>(self: Self) -> Result<<Q as >::Item, QueryAccessError>
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::into_components_mut_unchecked

*Function*

Consumes self and returns components for the current entity that match the query `Q` for the world lifetime `'w`,
or `None` if the entity does not have the components required by the query `Q`.

# Example

```
# use bevy_ecs::prelude::*;
#
#[derive(Component)]
struct X(usize);
#[derive(Component)]
struct Y(usize);

# let mut world = World::default();
let mut entity = world.spawn((X(0), Y(0)));
// Get mutable access to two components at once
// SAFETY: X and Y are different components
let (mut x, mut y) =
    unsafe { entity.into_components_mut_unchecked::<(&mut X, &mut Y)>() }.unwrap();
*x = X(1);
*y = Y(1);
// This would trigger undefined behavior, as the `&mut X`s would alias:
// entity.into_components_mut_unchecked::<(&mut X, &mut X)>();
```

# Safety
It is the caller's responsibility to ensure that
the `QueryData` does not provide aliasing mutable references to the same component.

# See also

- [`Self::into_components_mut`] for the safe version that performs aliasing checks

```rust
fn into_components_mut_unchecked<Q>(self: Self) -> Result<<Q as >::Item, QueryAccessError>
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::into_mut

*Function*

Consumes `self` and gets mutable access to the component of type `T`
with the world `'w` lifetime for the current entity.
Returns `None` if the entity does not have a component of type `T`.

# Panics

If the entity has been despawned while this `EntityWorldMut` is still alive.

```rust
fn into_mut<T>(self: Self) -> Option<Mut<'w, T>>
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::into_mut_assume_mutable

*Function*

Consumes `self` and gets mutable access to the component of type `T`
with the world `'w` lifetime for the current entity.
Returns `None` if the entity does not have a component of type `T`.

# Panics

If the entity has been despawned while this `EntityWorldMut` is still alive.

# Safety

- `T` must be a mutable component

```rust
fn into_mut_assume_mutable<T>(self: Self) -> Option<Mut<'w, T>>
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::into_world_mut

*Function*

Returns this entity's [`World`], consuming itself.

```rust
fn into_world_mut(self: Self) -> &'w  mut World
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::is_despawned

*Function*

Returns if the entity has been despawned.

Normally it shouldn't be needed to explicitly check if the entity has been despawned
between commands as this shouldn't happen. However, for some special cases where it
is known that a hook or an observer might despawn the entity while a [`EntityWorldMut`]
reference is still held, this method can be used to check if the entity is still alive
to avoid panicking when calling further methods.

```rust
fn is_despawned(self: &Self) -> bool
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::is_spawned

*Function*

Returns if the entity is spawned or not.

```rust
fn is_spawned(self: &Self) -> bool
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::modify_component

*Function*

Temporarily removes a [`Component`] `T` from this [`Entity`] and runs the
provided closure on it, returning the result if `T` was available.
This will trigger the `Remove` and `Discard` component hooks without
causing an archetype move.

This is most useful with immutable components, where removal and reinsertion
is the only way to modify a value.

If you do not need to ensure the above hooks are triggered, and your component
is mutable, prefer using [`get_mut`](EntityWorldMut::get_mut).

# Examples

```rust
# use bevy_ecs::prelude::*;
#
#[derive(Component, PartialEq, Eq, Debug)]
#[component(immutable)]
struct Foo(bool);

# let mut world = World::default();
# world.register_component::<Foo>();
#
# let entity = world.spawn(Foo(false)).id();
#
# let mut entity = world.entity_mut(entity);
#
# assert_eq!(entity.get::<Foo>(), Some(&Foo(false)));
#
entity.modify_component(|foo: &mut Foo| {
    foo.0 = true;
});
#
# assert_eq!(entity.get::<Foo>(), Some(&Foo(true)));
```

# Panics

If the entity has been despawned while this `EntityWorldMut` is still alive.

```rust
fn modify_component<T, R, impl FnOnce(&mut T) -> R>(self: & mut Self, f: impl Trait) -> Option<R>
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::observe

*Function*

Creates an [`Observer`](crate::observer::Observer) watching for an [`EntityEvent`] of type `E` whose [`EntityEvent::event_target`]
targets this entity.

# Panics

If the entity has been despawned while this `EntityWorldMut` is still alive.

Panics if the given system is an exclusive system.

```rust
fn observe<M, impl IntoEntityObserver<M>>(self: & mut Self, observer: impl Trait) -> & mut Self
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::remove

*Function*

Removes any components in the [`Bundle`] from the entity.

See [`EntityCommands::remove`](crate::system::EntityCommands::remove) for more details.

# Panics

If the entity has been despawned while this `EntityWorldMut` is still alive.

```rust
fn remove<T>(self: & mut Self) -> & mut Self
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::remove_reflect

*Function*

Removes from the entity the component or bundle with the given type path registered in [`AppTypeRegistry`].

If the type is a bundle, it will remove any components in that bundle regardless if the entity
contains all the components.

Does nothing if the type is a component and the entity does not have a component of the same type,
if the type is a bundle and the entity does not contain any of the components in the bundle,
or if [`AppTypeRegistry`] does not contain the reflection data for the given component.

# Panics

- If the entity has been despawned while this `EntityWorldMut` is still alive.
- If [`AppTypeRegistry`] is not present in the [`World`](crate::world::World).

# Note

Prefer to use the typed [`EntityWorldMut::remove`] if possible. Removing a reflected component
is much slower.

```rust
fn remove_reflect(self: & mut Self, component_type_path: Cow<'static, str>) -> & mut Self
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::replace_related

*Function*

Replaces all the related entities with a new set of entities.

Duplicated entities are removed, leaving only their first occurrence.

```rust
fn replace_related<R>(self: & mut Self, related: &[Entity]) -> & mut Self
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::replace_related_with_difference

*Function*

Replaces all the related entities with a new set of entities.

This is a more efficient of [`Self::replace_related`] which doesn't allocate.
The passed in arguments must adhere to these invariants:
- `entities_to_unrelate`: A slice of entities to remove from the relationship source.
  Entities need not be related to this entity, but must not appear in `entities_to_relate`
- `entities_to_relate`: A slice of entities to relate to this entity.
  This must contain all entities that will remain related (i.e. not those in `entities_to_unrelate`) plus the newly related entities.
- `newly_related_entities`: A subset of `entities_to_relate` containing only entities not already related to this entity.
- Slices **must not** contain any duplicates

# Warning

Violating these invariants may lead to panics, crashes or unpredictable engine behavior.

# Panics

Panics when debug assertions are enabled and any invariants are broken.


```rust
fn replace_related_with_difference<R>(self: & mut Self, entities_to_unrelate: &[Entity], entities_to_relate: &[Entity], newly_related_entities: &[Entity]) -> & mut Self
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::take

*Function*

Removes all components in the [`Bundle`] from the entity and returns their previous values.

**Note:** If the entity does not have every component in the bundle, this method will not
remove any of them.

# Panics

If the entity has been despawned while this `EntityWorldMut` is still alive.

```rust
fn take<T>(self: & mut Self) -> Option<T>
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::take_reflect

*Function*

Takes from the entity the component or bundle with the given type path registered in [`AppTypeRegistry`].

Does nothing and returns None if the type is a component and the entity does not have a component of the same type,
if the type is a bundle and the entity does not contain **every** component in the bundle,
or if [`AppTypeRegistry`] does not contain the reflection data for the given component.

# Panics

- If the entity has been despawned while this `EntityWorldMut` is still alive.
- If [`AppTypeRegistry`] is not present in the [`World`](crate::world::World).

# Note

Prefer to use the typed [`EntityWorldMut::take`] if possible. Taking a reflected component
is much slower.

```rust
fn take_reflect(self: & mut Self, component_type_path: Cow<'static, str>) -> Option<Box<dyn Reflect>>
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::trigger

*Function*

Passes the current entity into the given function, and triggers the [`EntityEvent`] returned by that function.
See [`EntityCommands::trigger`] for usage examples

[`EntityCommands::trigger`]: crate::system::EntityCommands::trigger

```rust
fn trigger<'t, E, impl FnOnce(Entity) -> E>(self: & mut Self, event_fn: impl Trait) -> & mut Self
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::try_resource_scope

*Function*

Temporarily removes the requested resource from the [`World`] if it exists, runs custom user code,
then re-adds the resource before returning. Returns `None` if the resource does not exist in the [`World`].

See [`World::try_resource_scope`] for further details.

```rust
fn try_resource_scope<R, U, impl FnOnce(&mut EntityWorldMut, Mut<R>) -> U>(self: & mut Self, f: impl Trait) -> Option<U>
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::with_children

*Function*

Spawns children of this entity (with a [`ChildOf`] relationship) by taking a function that operates on a [`ChildSpawner`].
See also [`with_related`](Self::with_related).

```rust
fn with_children<impl FnOnce(&mut ChildSpawner)>(self: & mut Self, func: impl Trait) -> & mut Self
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::with_related

*Function*

Spawns an entity related to this entity (with the `R` relationship) by taking a bundle

```rust
fn with_related<R, impl Bundle>(self: & mut Self, bundle: impl Trait) -> & mut Self
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::world_mut

*Function*

Returns this entity's world.

See [`EntityWorldMut::world_scope`] or [`EntityWorldMut::into_world_mut`] for a safe alternative.

# Safety
Caller must not modify the world in a way that changes the current entity's location
If the caller _does_ do something that could change the location, `self.update_location()`
must be called before using any other methods on this [`EntityWorldMut`].

```rust
fn world_mut(self: & mut Self) -> & mut World
```



## bevy_ecs::world::entity_access::world_mut::EntityWorldMut::world_scope

*Function*

Gives mutable access to this entity's [`World`] in a temporary scope.
This is a safe alternative to using [`EntityWorldMut::world_mut`].

# Examples

```
# use bevy_ecs::prelude::*;
#[derive(Resource, Default, Clone, Copy)]
struct R(u32);

# let mut world = World::new();
# world.init_resource::<R>();
# let mut entity = world.spawn_empty();
// This closure gives us temporary access to the world.
let new_r = entity.world_scope(|world: &mut World| {
    // Mutate the world while we have access to it.
    let mut r = world.resource_mut::<R>();
    r.0 += 1;

    // Return a value from the world before giving it back to the `EntityWorldMut`.
    *r
});
# assert_eq!(new_r.0, 1);
```

```rust
fn world_scope<U, impl FnOnce(&mut World) -> U>(self: & mut Self, f: impl Trait) -> U
```



