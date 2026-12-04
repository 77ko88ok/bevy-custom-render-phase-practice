**bevy_ecs > relationship**

# Module: relationship

## Contents

**Structs**

- [`ComponentRelationshipAccessor`](#componentrelationshipaccessor) - A type-safe convenience wrapper over [`RelationshipAccessor`].

**Enums**

- [`RelationshipAccessor`](#relationshipaccessor) - This enum describes a way to access the entities of [`Relationship`] and [`RelationshipTarget`] components
- [`RelationshipAccessorInitializer`](#relationshipaccessorinitializer) - Initializer enum for [`RelationshipAccessor`] that allows to configure relationship for dynamic components.
- [`RelationshipHookMode`](#relationshiphookmode) - Configures the conditions under which the Relationship insert/discard hooks will be run.

**Functions**

- [`clone_relationship_target`](#clone_relationship_target) - The "clone behavior" for [`RelationshipTarget`]. The [`RelationshipTarget`] will be populated with the proper components

**Traits**

- [`Relationship`](#relationship) - A [`Component`] on a "source" [`Entity`] that references another target [`Entity`], creating a "relationship" between them. Every [`Relationship`]
- [`RelationshipTarget`](#relationshiptarget) - A [`Component`] containing the collection of entities that relate to this [`Entity`] via the associated `Relationship` type.

**Type Aliases**

- [`SourceIter`](#sourceiter) - The iterator type for the source entities in a [`RelationshipTarget`] collection,

---

## bevy_ecs::relationship::ComponentRelationshipAccessor

*Struct*

A type-safe convenience wrapper over [`RelationshipAccessor`].

**Generic Parameters:**
- C

**Methods:**

- `fn relationship(entity_field_offset: usize) -> Self` - Create a new [`ComponentRelationshipAccessor`] for a [`Relationship`] component.
- `fn relationship_target() -> Self` - Create a new [`ComponentRelationshipAccessor`] for a [`RelationshipTarget`] component.



## bevy_ecs::relationship::Relationship

*Trait*

A [`Component`] on a "source" [`Entity`] that references another target [`Entity`], creating a "relationship" between them. Every [`Relationship`]
has a corresponding [`RelationshipTarget`] type (and vice-versa), which exists on the "target" entity of a relationship and contains the list of all
"source" entities that relate to the given "target".

A [`Relationship`] may only be one-to-many (or one-to-one): an [`Entity`] may point to at most one [`Entity`] through the [`Relationship`] component.

The [`Relationship`] component is the "source of truth" and the [`RelationshipTarget`] component reflects that source of truth. When a [`Relationship`]
component is inserted on an [`Entity`], the corresponding [`RelationshipTarget`] component is immediately inserted on the target component if it does
not already exist, and the "source" entity is automatically added to the [`RelationshipTarget`] collection (this is done via "component hooks").

A common example of a [`Relationship`] is the parent / child relationship. Bevy ECS includes a canonical form of this via the [`ChildOf`](crate::hierarchy::ChildOf)
[`Relationship`] and the [`Children`](crate::hierarchy::Children) [`RelationshipTarget`].

[`Relationship`] and [`RelationshipTarget`] should always be derived via the [`Component`] trait to ensure the hooks are set up properly.

## Derive

[`Relationship`] and [`RelationshipTarget`] can only be derived for structs with a single unnamed field, single named field
or for named structs where one field is annotated with `#[relationship]`.
If there are additional fields, they must all implement [`Default`].

[`RelationshipTarget`] also requires that the relationship field is private to prevent direct mutation,
ensuring the correctness of relationships.
```
# use bevy_ecs::component::Component;
# use bevy_ecs::entity::Entity;
#[derive(Component)]
#[relationship(relationship_target = Children)]
pub struct ChildOf {
    #[relationship]
    pub parent: Entity,
    internal: u8,
};

#[derive(Component)]
#[relationship_target(relationship = ChildOf)]
pub struct Children(Vec<Entity>);
```

A one-to-one relationship can be created by putting a single [`Entity`] in the [`RelationshipTarget`]'s field.
In that case, if another entity is added to the relationship, the original entity is removed.

```
# use bevy_ecs::component::Component;
# use bevy_ecs::entity::Entity;
#[derive(Component)]
#[relationship(relationship_target = View)]
pub struct ViewOf(pub Entity);

#[derive(Component)]
#[relationship_target(relationship = ViewOf)]
pub struct View(Entity);
```

When deriving [`RelationshipTarget`] you can specify the `#[relationship_target(linked_spawn)]` attribute to
automatically despawn entities stored in an entity's [`RelationshipTarget`] when that entity is despawned:

```
# use bevy_ecs::component::Component;
# use bevy_ecs::entity::Entity;
#[derive(Component)]
#[relationship(relationship_target = Children)]
pub struct ChildOf(pub Entity);

#[derive(Component)]
#[relationship_target(relationship = ChildOf, linked_spawn)]
pub struct Children(Vec<Entity>);
```

By default, relationships cannot point to their own entity. If you want to allow self-referential
relationships, you can use the `allow_self_referential` attribute:

```
# use bevy_ecs::component::Component;
# use bevy_ecs::entity::Entity;
#[derive(Component)]
#[relationship(relationship_target = PeopleILike, allow_self_referential)]
pub struct LikedBy(pub Entity);

#[derive(Component)]
#[relationship_target(relationship = LikedBy)]
pub struct PeopleILike(Vec<Entity>);
```

**Methods:**

- `RelationshipTarget`: The [`Component`] added to the "target" entities of this [`Relationship`], which contains the list of all "source"
- `ALLOW_SELF_REFERENTIAL`: If `true`, a relationship is allowed to point to its own entity.
- `get`: Gets the [`Entity`] ID of the related entity.
- `from`: Creates this [`Relationship`] from the given `entity`.
- `set_risky`: Changes the current [`Entity`] ID of the entity containing the [`RelationshipTarget`] to another one.
- `on_insert`: The `on_insert` component hook that maintains the [`Relationship`] / [`RelationshipTarget`] connection.
- `on_discard`: The `on_discard` component hook that maintains the [`Relationship`] / [`RelationshipTarget`] connection.



## bevy_ecs::relationship::RelationshipAccessor

*Enum*

This enum describes a way to access the entities of [`Relationship`] and [`RelationshipTarget`] components
in a type-erased context.

**Variants:**
- `Relationship{ entity_field_offset: usize, linked_spawn: bool, allow_self_referential: bool, relationship_target: crate::ComponentId }` - This component is a [`Relationship`].
- `RelationshipTarget{ iter: fn(...), linked_spawn: bool, allow_self_referential: bool, relationship: crate::ComponentId }` - This component is a [`RelationshipTarget`].

**Methods:**

- `fn counterpart_id(self: &Self) -> ComponentId` - Returns [`ComponentId`] of [`RelationshipTarget`] for this [`Relationship`] and vice-versa.
- `fn linked_spawn(self: &Self) -> bool` - Returns the value of [`RelationshipTarget::LINKED_SPAWN`].
- `fn allow_self_referential(self: &Self) -> bool` - Returns the value of [`Relationship::ALLOW_SELF_REFERENTIAL`].

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ecs::relationship::RelationshipAccessorInitializer

*Enum*

Initializer enum for [`RelationshipAccessor`] that allows to configure relationship for dynamic components.

**Variants:**
- `Relationship{ entity_field_offset: usize, linked_spawn: bool, allow_self_referential: bool, relationship_target_getter: bevy_platform::sync::Arc<dyn Fn> }` - Describes a [`Relationship`] component.
- `RelationshipTarget{ iter: fn(...), linked_spawn: bool, allow_self_referential: bool, relationship_getter: bevy_platform::sync::Arc<dyn Fn> }` - Describes a [`RelationshipTarget`] component.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ecs::relationship::RelationshipHookMode

*Enum*

Configures the conditions under which the Relationship insert/discard hooks will be run.

**Variants:**
- `Run` - Relationship insert/discard hooks will always run
- `RunIfNotLinked` - Relationship insert/discard hooks will run if [`RelationshipTarget::LINKED_SPAWN`] is false
- `Skip` - Relationship insert/discard hooks will always be skipped

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_ecs::relationship::RelationshipTarget

*Trait*

A [`Component`] containing the collection of entities that relate to this [`Entity`] via the associated `Relationship` type.
See the [`Relationship`] documentation for more information.

**Methods:**

- `LINKED_SPAWN`: If this is true, when despawning or cloning (when [linked cloning is enabled](crate::entity::EntityClonerBuilder::linked_cloning)), the related entities targeting this entity will also be despawned or cloned.
- `Relationship`: The [`Relationship`] that populates this [`RelationshipTarget`] collection.
- `Collection`: The collection type that stores the "source" entities for this [`RelationshipTarget`] component.
- `collection`: Returns a reference to the stored [`RelationshipTarget::Collection`].
- `collection_mut_risky`: Returns a mutable reference to the stored [`RelationshipTarget::Collection`].
- `from_collection_risky`: Creates a new [`RelationshipTarget`] from the given [`RelationshipTarget::Collection`].
- `on_discard`: The `on_discard` component hook that maintains the [`Relationship`] / [`RelationshipTarget`] connection.
- `on_despawn`: The `on_despawn` component hook that despawns entities stored in an entity's [`RelationshipTarget`] when
- `with_capacity`: Creates this [`RelationshipTarget`] with the given pre-allocated entity capacity.
- `iter`: Iterates the entities stored in this collection.
- `len`: Returns the number of entities in this collection.
- `is_empty`: Returns true if this entity collection is empty.



## bevy_ecs::relationship::SourceIter

*Type Alias*: `<<R as RelationshipTarget>::Collection as RelationshipSourceCollection>::SourceIter`

The iterator type for the source entities in a [`RelationshipTarget`] collection,
as defined in the [`RelationshipSourceCollection`] trait.



## bevy_ecs::relationship::clone_relationship_target

*Function*

The "clone behavior" for [`RelationshipTarget`]. The [`RelationshipTarget`] will be populated with the proper components
when the corresponding [`Relationship`] sources of truth are inserted. Cloning the actual entities
in the original [`RelationshipTarget`] would result in duplicates, so we don't do that!

This will also queue up clones of the relationship sources if the [`EntityCloner`](crate::entity::EntityCloner) is configured
to spawn recursively.

```rust
fn clone_relationship_target<T>(component: &T, cloned: & mut T, context: & mut crate::ComponentCloneCtx)
```



