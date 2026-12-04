**bevy_ecs > hierarchy**

# Module: hierarchy

## Contents

**Structs**

- [`ChildOf`](#childof) - Stores the parent entity of this child entity with this component.
- [`ChildOfTemplate`](#childoftemplate)
- [`Children`](#children) - Tracks which entities are children of this parent entity.

**Type Aliases**

- [`ChildSpawner`](#childspawner) - A type alias over [`RelatedSpawner`] used to spawn child entities containing a [`ChildOf`] relationship.
- [`ChildSpawnerCommands`](#childspawnercommands) - A type alias over [`RelatedSpawnerCommands`] used to spawn child entities containing a [`ChildOf`] relationship.

---

## bevy_ecs::hierarchy::ChildOf

*Struct*

Stores the parent entity of this child entity with this component.

This is a [`Relationship`] component, and creates the canonical
"parent / child" hierarchy. This is the "source of truth" component, and it pairs with
the [`Children`] [`RelationshipTarget`](crate::relationship::RelationshipTarget).

This relationship should be used for things like:

1. Organizing entities in a scene
2. Propagating configuration or data inherited from a parent, such as "visibility" or "world-space global transforms".
3. Ensuring a hierarchy is despawned when an entity is despawned.

[`ChildOf`] contains a single "target" [`Entity`]. When [`ChildOf`] is inserted on a "source" entity,
the "target" entity will automatically (and immediately, via a component hook) have a [`Children`]
component inserted, and the "source" entity will be added to that [`Children`] instance.

If the [`ChildOf`] component is replaced with a different "target" entity, the old target's [`Children`]
will be automatically (and immediately, via a component hook) be updated to reflect that change.

Likewise, when the [`ChildOf`] component is removed, the "source" entity will be removed from the old
target's [`Children`]. If this results in [`Children`] being empty, [`Children`] will be automatically removed.

When a parent is despawned, all children (and their descendants) will _also_ be despawned.

You can create parent-child relationships in a variety of ways. The most direct way is to insert a [`ChildOf`] component:

```
# use bevy_ecs::prelude::*;
# let mut world = World::new();
let root = world.spawn_empty().id();
let child1 = world.spawn(ChildOf(root)).id();
let child2 = world.spawn(ChildOf(root)).id();
let grandchild = world.spawn(ChildOf(child1)).id();

assert_eq!(&**world.entity(root).get::<Children>().unwrap(), &[child1, child2]);
assert_eq!(&**world.entity(child1).get::<Children>().unwrap(), &[grandchild]);

world.entity_mut(child2).remove::<ChildOf>();
assert_eq!(&**world.entity(root).get::<Children>().unwrap(), &[child1]);

world.entity_mut(root).despawn();
assert!(world.get_entity(root).is_err());
assert!(world.get_entity(child1).is_err());
assert!(world.get_entity(grandchild).is_err());
```

However if you are spawning many children, you might want to use the [`EntityWorldMut::with_children`] helper instead:

```
# use bevy_ecs::prelude::*;
# let mut world = World::new();
let mut child1 = None;
let mut child2 = None;
let mut grandchild = None;
let root = world.spawn_empty().with_children(|p| {
    child1 = Some(p.spawn_empty().with_children(|p| {
        grandchild = Some(p.spawn_empty().id());
    }).id());
    child2 = Some(p.spawn_empty().id());
}).id();

assert_eq!(&**world.entity(root).get::<Children>().unwrap(), &[child1.unwrap(), child2.unwrap()]);
assert_eq!(&**world.entity(child1.unwrap()).get::<Children>().unwrap(), &[grandchild.unwrap()]);
```

[`Relationship`]: crate::relationship::Relationship

**Tuple Struct**: `(crate::entity::Entity)`

**Methods:**

- `fn parent(self: &Self) -> Entity` - The parent entity of this child entity.

**Traits:** FromTemplate, Eq

**Trait Implementations:**

- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Relationship**
  - `fn get(self: &Self) -> bevy_ecs::entity::Entity`
  - `fn from(entity: bevy_ecs::entity::Entity) -> Self`
  - `fn set_risky(self: & mut Self, entity: bevy_ecs::entity::Entity)`
- **FromWorld**
  - `fn from_world(_world: & mut World) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **TupleStruct**
  - `fn field(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::tuple_struct::TupleStructFieldIter`
  - `fn to_dynamic_tuple_struct(self: &Self) -> ::core::result::Result<bevy_reflect::tuple_struct::DynamicTupleStruct, bevy_reflect::ReflectCloneError>`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn on_insert() -> ::core::option::Option<bevy_ecs::lifecycle::ComponentHook>`
  - `fn on_discard() -> ::core::option::Option<bevy_ecs::lifecycle::ComponentHook>`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn map_entities<M>(this: & mut Self, mapper: & mut M)`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## bevy_ecs::hierarchy::ChildOfTemplate

*Struct*

**Tuple Struct**: `(<crate::entity::Entity as bevy_ecs::template::FromTemplate>::Template)`

**Trait Implementations:**

- **Template**
  - `fn build_template(self: &Self, context: & mut bevy_ecs::template::TemplateContext) -> bevy_ecs::error::Result<<Self as >::Output>`
  - `fn clone_template(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## bevy_ecs::hierarchy::ChildSpawner

*Type Alias*: `crate::RelatedSpawner<'w, ChildOf>`

A type alias over [`RelatedSpawner`] used to spawn child entities containing a [`ChildOf`] relationship.



## bevy_ecs::hierarchy::ChildSpawnerCommands

*Type Alias*: `crate::RelatedSpawnerCommands<'w, ChildOf>`

A type alias over [`RelatedSpawnerCommands`] used to spawn child entities containing a [`ChildOf`] relationship.



## bevy_ecs::hierarchy::Children

*Struct*

Tracks which entities are children of this parent entity.

A [`RelationshipTarget`] collection component that is populated
with entities that "target" this entity with the [`ChildOf`] [`Relationship`] component.

Together, these components form the "canonical parent-child hierarchy". See the [`ChildOf`] component for the full
description of this relationship and instructions on how to use it.

# Usage

Like all [`RelationshipTarget`] components, this data should not be directly manipulated to avoid desynchronization.
Instead, modify the [`ChildOf`] components on the "source" entities.

To access the children of an entity, you can iterate over the [`Children`] component,
using the [`IntoIterator`] trait.
For more complex access patterns, see the [`RelationshipTarget`] trait.

[`Relationship`]: crate::relationship::Relationship
[`RelationshipTarget`]: crate::relationship::RelationshipTarget

**Tuple Struct**: `()`

**Methods:**

- `fn swap(self: & mut Self, a_index: usize, b_index: usize)` - Swaps the child at `a_index` with the child at `b_index`.
- `fn sort_by<F>(self: & mut Self, compare: F)` - Sorts children [stably](https://en.wikipedia.org/wiki/Sorting_algorithm#Stability)
- `fn sort_by_key<K, F>(self: & mut Self, compare: F)` - Sorts children [stably](https://en.wikipedia.org/wiki/Sorting_algorithm#Stability)
- `fn sort_by_cached_key<K, F>(self: & mut Self, compare: F)` - Sorts children [stably](https://en.wikipedia.org/wiki/Sorting_algorithm#Stability)
- `fn sort_unstable_by<F>(self: & mut Self, compare: F)` - Sorts children [unstably](https://en.wikipedia.org/wiki/Sorting_algorithm#Stability)
- `fn sort_unstable_by_key<K, F>(self: & mut Self, compare: F)` - Sorts children [unstably](https://en.wikipedia.org/wiki/Sorting_algorithm#Stability)

**Traits:** Eq

**Trait Implementations:**

- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **TupleStruct**
  - `fn field(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::tuple_struct::TupleStructFieldIter`
  - `fn to_dynamic_tuple_struct(self: &Self) -> ::core::result::Result<bevy_reflect::tuple_struct::DynamicTupleStruct, bevy_reflect::ReflectCloneError>`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Default**
  - `fn default() -> Self`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn on_discard() -> ::core::option::Option<bevy_ecs::lifecycle::ComponentHook>`
  - `fn on_despawn() -> ::core::option::Option<bevy_ecs::lifecycle::ComponentHook>`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn map_entities<M>(this: & mut Self, mapper: & mut M)`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **RelationshipTarget**
  - `fn collection(self: &Self) -> &<Self as >::Collection`
  - `fn collection_mut_risky(self: & mut Self) -> & mut <Self as >::Collection`
  - `fn from_collection_risky(collection: <Self as >::Collection) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



