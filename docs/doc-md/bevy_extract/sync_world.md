**bevy_extract > sync_world**

# Module: sync_world

## Contents

**Structs**

- [`MainEntity`](#mainentity) - Component added on the sub world entities to keep track of the corresponding main world entity.
- [`SubEntity`](#subentity) - Component added on the main world entities that are synced to the Sub World in order to keep track of the corresponding sub world entity.
- [`SyncToSubWorld`](#synctosubworld) - Marker component that indicates that its entity needs to be synchronized to the sub world.
- [`SyncWorldPlugin`](#syncworldplugin) - A plugin that synchronizes entities with [`SyncToSubWorld`] between the main world and the sub world.
- [`TemporaryEntity`](#temporaryentity) - Marker component that indicates that its entity needs to be despawned at the end of the frame.

**Type Aliases**

- [`MainEntityHashMap`](#mainentityhashmap) - A [`HashMap`] pre-configured to use [`EntityHash`] hashing with a [`MainEntity`].
- [`MainEntityHashSet`](#mainentityhashset) - A [`HashSet`] pre-configured to use [`EntityHash`] hashing with a [`MainEntity`].

---

## bevy_extract::sync_world::MainEntity

*Struct*

Component added on the sub world entities to keep track of the corresponding main world entity.

Can also be used as a newtype wrapper for main world entities.

**Tuple Struct**: `()`

**Methods:**

- `fn id(self: &Self) -> Entity`

**Traits:** ReadOnlyQueryData, EntityEquivalent, IterQueryData, Eq, ArchetypeQueryData, Copy, SingleEntityQueryData

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **ReleaseStateQueryData**
  - `fn release_state<'w>(item: <Self as >::Item) -> <Self as >::Item`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **From**
  - `fn from(entity: Entity) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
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
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **ContainsEntity**
  - `fn entity(self: &Self) -> Entity`
- **QueryData**
  - `fn shrink<'wlong, 'wshort, 's>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn fetch<'w, 's>(state: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, table_row: TableRow) -> Option<<Self as >::Item>`
  - `fn iter_access(state: &<Self as >::State) -> impl Trait`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, component_id: &'s ComponentId, last_run: Tick, this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w, 's>(fetch: & mut <Self as >::Fetch, component_id: &ComponentId, archetype: &'w Archetype, table: &'w Table)`
  - `fn set_table<'w, 's>(fetch: & mut <Self as >::Fetch, component_id: &'s ComponentId, table: &'w Table)`
  - `fn update_component_access(component_id: &ComponentId, access: & mut FilteredAccess)`
  - `fn init_nested_access(_state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> ComponentId`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(state: &ComponentId, set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(_state: & mut <Self as >::State, _world: UnsafeWorldCell)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **TupleStruct**
  - `fn field(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::tuple_struct::TupleStructFieldIter`
  - `fn to_dynamic_tuple_struct(self: &Self) -> ::core::result::Result<bevy_reflect::tuple_struct::DynamicTupleStruct, bevy_reflect::ReflectCloneError>`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## bevy_extract::sync_world::MainEntityHashMap

*Type Alias*: `bevy_ecs::entity::hash_map::EntityEquivalentHashMap<MainEntity, V>`

A [`HashMap`] pre-configured to use [`EntityHash`] hashing with a [`MainEntity`].

[`HashMap`]: `bevy_ecs::entity::hash_map::EntityEquivalentHashMap`
[`EntityHash`]: `bevy_ecs::entity::EntityHash`



## bevy_extract::sync_world::MainEntityHashSet

*Type Alias*: `bevy_ecs::entity::hash_set::EntityEquivalentHashSet<MainEntity>`

A [`HashSet`] pre-configured to use [`EntityHash`] hashing with a [`MainEntity`].

[`HashSet`]: `bevy_ecs::entity::hash_set::EntityEquivalentHashSet`
[`EntityHash`]: `bevy_ecs::entity::EntityHash`



## bevy_extract::sync_world::SubEntity

*Struct*

Component added on the main world entities that are synced to the Sub World in order to keep track of the corresponding sub world entity.

Can also be used as a newtype wrapper for sub world entities.

**Generic Parameters:**
- L

**Tuple Struct**: `()`

**Methods:**

- `fn id(self: &Self) -> Entity`

**Traits:** Copy, ReadOnlyQueryData, ArchetypeQueryData, IterQueryData, Eq, SingleEntityQueryData, EntityEquivalent

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **ContainsEntity**
  - `fn entity(self: &Self) -> Entity`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, component_id: &'s ComponentId, last_run: Tick, this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w, 's>(fetch: & mut <Self as >::Fetch, component_id: &'s ComponentId, archetype: &'w Archetype, table: &'w Table)`
  - `fn set_table<'w, 's>(fetch: & mut <Self as >::Fetch, component_id: &'s ComponentId, table: &'w Table)`
  - `fn update_component_access(component_id: &ComponentId, access: & mut FilteredAccess)`
  - `fn init_nested_access(_state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> ComponentId`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(state: &ComponentId, set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(_state: & mut <Self as >::State, _world: UnsafeWorldCell)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **ReleaseStateQueryData**
  - `fn release_state<'w>(item: <Self as >::Item) -> <Self as >::Item`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **QueryData**
  - `fn shrink<'wlong, 'wshort, 's>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn fetch<'w, 's>(state: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, table_row: TableRow) -> Option<<Self as >::Item>`
  - `fn iter_access(state: &<Self as >::State) -> impl Trait`
- **From**
  - `fn from(entity: Entity) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_extract::sync_world::SyncToSubWorld

*Struct*

Marker component that indicates that its entity needs to be synchronized to the sub world.

This component is automatically added as a required component by [`ExtractComponentPlugin`] and [`SyncComponentPlugin`].
For more information see [`SyncWorldPlugin`].

NOTE: This component should persist throughout the entity's entire lifecycle.
If this component is removed from its entity, the entity will be despawned.

[`ExtractComponentPlugin`]: crate::extract_component::ExtractComponentPlugin
[`SyncComponentPlugin`]: crate::sync_component::SyncComponentPlugin

**Generic Parameters:**
- L

**Tuple Struct**: `()`

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_extract::sync_world::SyncWorldPlugin

*Struct*

A plugin that synchronizes entities with [`SyncToSubWorld`] between the main world and the sub world.

All entities with the [`SyncToSubWorld`] component are kept in sync. It
is automatically added as a required component by [`ExtractComponentPlugin`]
and [`SyncComponentPlugin`], so it doesn't need to be added manually when
spawning or as a required component when either of these plugins are used.

# Implementation

[`SyncWorldPlugin`] is the first thing that runs every frame and it maintains an entity-to-entity mapping
between the main world and the sub world.
It does so by spawning and despawning entities in the sub world, to match spawned and despawned entities in the main world.
The link between synced entities is maintained by the [`SubEntity`] and [`MainEntity`] components.

The [`SubEntity`] contains the corresponding sub world entity of a main world entity, while [`MainEntity`] contains
the corresponding main world entity of a sub world entity.
For convenience, [`QueryData`](bevy_ecs::query::QueryData) implementations are provided for both components:
adding [`MainEntity`] to a query (without a `&`) will return the corresponding main world [`Entity`],
and adding [`SubEntity`] will return the corresponding sub world [`Entity`].
If you have access to the component itself, the underlying entities can be accessed by calling `.id()`.

Synchronization is necessary preparation for extraction ([`ExtractSchedule`](crate::ExtractSchedule)), which copies over component data from the main
to the sub world for these entities.

```text
|--------------------------------------------------------------------|
|      |         |          Main world update                        |
| sync | extract |---------------------------------------------------|
|      |         |         Sub world update                       |
|--------------------------------------------------------------------|
```

An example for synchronized main entities 1v1 and 18v1

```text
|---------------------------Main World------------------------------|
|  Entity  |                    Component                           |
|-------------------------------------------------------------------|
| ID: 1v1  | PointLight | SubEntity(ID: 3V1) | SyncToSubWorld |
| ID: 18v1 | PointLight | SubEntity(ID: 5V1) | SyncToSubWorld |
|-------------------------------------------------------------------|

|----------Sub world-----------|
|  Entity  |       Component      |
|---------------------------------|
| ID: 3v1  | MainEntity(ID: 1V1)  |
| ID: 5v1  | MainEntity(ID: 18V1) |
|---------------------------------|

```

Note that this effectively establishes a link between the main world entity and the sub world entity.
Not every entity needs to be synchronized, however; only entities with the [`SyncToSubWorld`] component are synced.
Adding [`SyncToSubWorld`] to a main world component will establish such a link.
Once a synchronized main entity is despawned, its corresponding sub entity will be automatically
despawned in the next `sync`.

The sync step does not copy any of component data between worlds, since its often not necessary to transfer over all
the components of a main world entity.
A sub world may care about a `Position` component, but may not care about a `Velocity` component.
The extraction happens in its own step, independently from, and after synchronization.

Moreover, [`SyncWorldPlugin`] only synchronizes *entities*. [`Asset`]s like meshes and textures are handled
differently.

[`ExtractComponentPlugin`]: crate::extract_component::ExtractComponentPlugin
[`SyncComponentPlugin`]: crate::sync_component::SyncComponentPlugin
[`Asset`]: https://docs.rs/bevy/latest/bevy/asset/trait.Asset.html

**Generic Parameters:**
- L

**Tuple Struct**: `()`

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut bevy_app::App)`
- **Default**
  - `fn default() -> Self`



## bevy_extract::sync_world::TemporaryEntity

*Struct*

Marker component that indicates that its entity needs to be despawned at the end of the frame.

**Generic Parameters:**
- L

**Tuple Struct**: `()`

**Traits:** Copy

**Trait Implementations:**

- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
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
- **TupleStruct**
  - `fn field(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::tuple_struct::TupleStructFieldIter`
  - `fn to_dynamic_tuple_struct(self: &Self) -> ::core::result::Result<bevy_reflect::tuple_struct::DynamicTupleStruct, bevy_reflect::ReflectCloneError>`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



