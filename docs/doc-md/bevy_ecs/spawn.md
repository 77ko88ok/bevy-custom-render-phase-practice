**bevy_ecs > spawn**

# Module: spawn

## Contents

**Structs**

- [`Spawn`](#spawn) - A wrapper over a [`Bundle`] indicating that an entity should be spawned with that [`Bundle`].
- [`SpawnIter`](#spawniter) - A [`SpawnableList`] that spawns entities using an iterator of a given [`Bundle`]:
- [`SpawnOneRelated`](#spawnonerelated) - A [`Bundle`] that:
- [`SpawnRelatedBundle`](#spawnrelatedbundle) - A [`Bundle`] that:
- [`SpawnWith`](#spawnwith) - A [`SpawnableList`] that spawns entities using a [`FnOnce`] with a [`RelatedSpawner`] as an argument:
- [`WithOneRelated`](#withonerelated) - A wrapper over an [`Entity`] indicating that an entity should be added.
- [`WithRelated`](#withrelated) - A [`SpawnableList`] that links already spawned entities to the root entity via relations of type `I`.

**Traits**

- [`SpawnRelated`](#spawnrelated) - [`RelationshipTarget`] methods that create a [`Bundle`] with a [`DynamicBundle::Effect`] that:
- [`SpawnableList`](#spawnablelist) - A spawn-able list of changes to a given [`World`] and relative to a given [`Entity`]. This is generally used

---

## bevy_ecs::spawn::Spawn

*Struct*

A wrapper over a [`Bundle`] indicating that an entity should be spawned with that [`Bundle`].
This is intended to be used for hierarchical spawning via traits like [`SpawnableList`] and [`SpawnRelated`].

Also see the [`children`](crate::children) and [`related`](crate::related) macros that abstract over the [`Spawn`] API.

```
# use bevy_ecs::hierarchy::Children;
# use bevy_ecs::spawn::{Spawn, SpawnRelated};
# use bevy_ecs::name::Name;
# use bevy_ecs::world::World;
let mut world = World::new();
world.spawn((
    Name::new("Root"),
    Children::spawn((
        Spawn(Name::new("Child1")),
        Spawn((
            Name::new("Child2"),
            Children::spawn(Spawn(Name::new("Grandchild"))),
        ))
    )),
));
```

**Generic Parameters:**
- B

**Tuple Struct**: `(B)`

**Trait Implementations:**

- **SpawnableList**
  - `fn spawn(this: MovingPtr<Self>, world: & mut World, entity: Entity)`
  - `fn size_hint(self: &Self) -> usize`



## bevy_ecs::spawn::SpawnIter

*Struct*

A [`SpawnableList`] that spawns entities using an iterator of a given [`Bundle`]:

```
# use bevy_ecs::hierarchy::Children;
# use bevy_ecs::spawn::{Spawn, SpawnIter, SpawnRelated};
# use bevy_ecs::name::Name;
# use bevy_ecs::world::World;
let mut world = World::new();
world.spawn((
    Name::new("Root"),
    Children::spawn((
        Spawn(Name::new("Child1")),
        SpawnIter(["Child2", "Child3"].into_iter().map(Name::new)),
    )),
));
```

**Generic Parameters:**
- I

**Tuple Struct**: `(I)`

**Trait Implementations:**

- **SpawnableList**
  - `fn spawn(this: MovingPtr<Self>, world: & mut World, entity: Entity)`
  - `fn size_hint(self: &Self) -> usize`



## bevy_ecs::spawn::SpawnOneRelated

*Struct*

A [`Bundle`] that:
1. Contains a [`RelationshipTarget`] component (associated with the given [`Relationship`]). This reserves space for a single entity.
2. Spawns a single related entity containing the given `B` [`Bundle`] and the given [`Relationship`].

This is intended to be created using [`SpawnRelated`].

**Generic Parameters:**
- R
- B

**Trait Implementations:**

- **Bundle**
  - `fn get_component_ids(components: &crate::component::Components) -> impl Trait`
- **DynamicBundle**
  - `fn get_components<impl FnMut(crate::component::StorageType, bevy_ptr::OwningPtr<'_>)>(ptr: MovingPtr<Self>, func: & mut impl Trait)`
  - `fn apply_effect(ptr: MovingPtr<MaybeUninit<Self>>, entity: & mut EntityWorldMut)`



## bevy_ecs::spawn::SpawnRelated

*Trait*

[`RelationshipTarget`] methods that create a [`Bundle`] with a [`DynamicBundle::Effect`] that:

1. Contains the [`RelationshipTarget`] component, pre-allocated with the necessary space for spawned entities.
2. Spawns an entity (or a list of entities) that relate to the entity the [`Bundle`] is added to via the [`RelationshipTarget::Relationship`].

**Methods:**

- `spawn`: Returns a [`Bundle`] containing this [`RelationshipTarget`] component. It also spawns a [`SpawnableList`] of entities, each related to the bundle's entity
- `spawn_one`: Returns a [`Bundle`] containing this [`RelationshipTarget`] component. It also spawns a single entity containing [`Bundle`] that is related to the bundle's entity



## bevy_ecs::spawn::SpawnRelatedBundle

*Struct*

A [`Bundle`] that:
1. Contains a [`RelationshipTarget`] component (associated with the given [`Relationship`]). This reserves space for the [`SpawnableList`].
2. Spawns a [`SpawnableList`] of related entities with a given [`Relationship`].

This is intended to be created using [`SpawnRelated`].

**Generic Parameters:**
- R
- L

**Trait Implementations:**

- **Bundle**
  - `fn get_component_ids(components: &crate::component::Components) -> impl Trait`
- **DynamicBundle**
  - `fn get_components<impl FnMut(crate::component::StorageType, bevy_ptr::OwningPtr<'_>)>(ptr: MovingPtr<Self>, func: & mut impl Trait)`
  - `fn apply_effect(ptr: MovingPtr<MaybeUninit<Self>>, entity: & mut EntityWorldMut)`



## bevy_ecs::spawn::SpawnWith

*Struct*

A [`SpawnableList`] that spawns entities using a [`FnOnce`] with a [`RelatedSpawner`] as an argument:

```
# use bevy_ecs::hierarchy::{Children, ChildOf};
# use bevy_ecs::spawn::{Spawn, SpawnWith, SpawnRelated};
# use bevy_ecs::name::Name;
# use bevy_ecs::relationship::RelatedSpawner;
# use bevy_ecs::world::World;
let mut world = World::new();
world.spawn((
    Name::new("Root"),
    Children::spawn((
        Spawn(Name::new("Child1")),
        SpawnWith(|parent: &mut RelatedSpawner<ChildOf>| {
            parent.spawn(Name::new("Child2"));
            parent.spawn(Name::new("Child3"));
        }),
    )),
));
```

**Generic Parameters:**
- F

**Tuple Struct**: `(F)`

**Trait Implementations:**

- **SpawnableList**
  - `fn spawn(this: MovingPtr<Self>, world: & mut World, entity: Entity)`
  - `fn size_hint(self: &Self) -> usize`



## bevy_ecs::spawn::SpawnableList

*Trait*

A spawn-able list of changes to a given [`World`] and relative to a given [`Entity`]. This is generally used
for spawning "related" entities, such as children.

**Methods:**

- `spawn`: Spawn this list of changes in a given [`World`] and relative to a given [`Entity`]. This is generally used
- `size_hint`: Returns a size hint, which is used to reserve space for this list in a [`RelationshipTarget`]. This should be



## bevy_ecs::spawn::WithOneRelated

*Struct*

A wrapper over an [`Entity`] indicating that an entity should be added.
This is intended to be used for hierarchical spawning via traits like [`SpawnableList`] and [`SpawnRelated`].

Unlike [`WithRelated`] this only adds one entity.

Also see the [`children`](crate::children) and [`related`](crate::related) macros that abstract over the [`Spawn`] API.

```
# use bevy_ecs::hierarchy::Children;
# use bevy_ecs::spawn::{Spawn, WithOneRelated, SpawnRelated};
# use bevy_ecs::name::Name;
# use bevy_ecs::world::World;
let mut world = World::new();

let child1 = world.spawn(Name::new("Child1")).id();

world.spawn((
    Name::new("Root"),
    Children::spawn((
        // This adds the already existing entity as a child of Root.
        WithOneRelated(child1),
    )),
));
```

**Tuple Struct**: `(crate::entity::Entity)`

**Trait Implementations:**

- **SpawnableList**
  - `fn spawn(this: MovingPtr<Self>, world: & mut World, entity: Entity)`
  - `fn size_hint(self: &Self) -> usize`



## bevy_ecs::spawn::WithRelated

*Struct*

A [`SpawnableList`] that links already spawned entities to the root entity via relations of type `I`.

This is useful if the entity has already been spawned earlier or if you spawn multiple relationships link to the same entity at the same time.
If you only need to do this for a single entity, consider using [`WithOneRelated`].

```
# use bevy_ecs::hierarchy::Children;
# use bevy_ecs::spawn::{Spawn, WithRelated, SpawnRelated};
# use bevy_ecs::name::Name;
# use bevy_ecs::world::World;
let mut world = World::new();

let child2 = world.spawn(Name::new("Child2")).id();
let child3 = world.spawn(Name::new("Child3")).id();

world.spawn((
    Name::new("Root"),
    Children::spawn((
        Spawn(Name::new("Child1")),
        // This adds the already existing entities as children of Root.
        WithRelated::new([child2, child3]),
    )),
));
```

**Generic Parameters:**
- I

**Tuple Struct**: `(I)`

**Methods:**

- `fn new<impl IntoIterator<IntoIter = I>>(iter: impl Trait) -> Self` - Creates a new [`WithRelated`] from a collection of entities.

**Trait Implementations:**

- **SpawnableList**
  - `fn spawn(this: MovingPtr<Self>, world: & mut World, entity: Entity)`
  - `fn size_hint(self: &Self) -> usize`



