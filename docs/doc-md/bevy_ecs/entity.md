**bevy_ecs > entity**

# Module: entity

## Contents

**Modules**

- [`hash_map`](#hash_map) - Contains the [`EntityEquivalentHashMap`] type, a [`HashMap`] pre-configured to use [`EntityHash`] hashing.
- [`hash_set`](#hash_set) - Contains the [`EntityEquivalentHashSet`] type, a [`HashSet`] pre-configured to use [`EntityHash`] hashing.
- [`index_map`](#index_map) - Contains the [`EntityEquivalentIndexMap`] type, an [`IndexMap`] pre-configured to use [`EntityHash`] hashing.
- [`index_set`](#index_set) - Contains the [`EntityEquivalentIndexSet`] type, a [`IndexSet`] pre-configured to use [`EntityHash`] hashing.
- [`unique_array`](#unique_array) - A wrapper around entity arrays with a uniqueness invariant.
- [`unique_slice`](#unique_slice) - A wrapper around entity slices with a uniqueness invariant.
- [`unique_vec`](#unique_vec) - A wrapper around entity [`Vec`]s with a uniqueness invariant.

**Structs**

- [`AllocEntitiesIterator`](#allocentitiesiterator) - An [`Iterator`] returning a sequence of unique [`Entity`] values from [`Entities`].
- [`Entities`](#entities) - [`Entities`] tracks all known [`EntityIndex`]s and their metadata.
- [`Entity`](#entity) - Unique identifier for an entity in a [`World`].
- [`EntityAllocator`](#entityallocator) - Allocates [`Entity`] ids uniquely.
- [`EntityGeneration`](#entitygeneration) - This tracks different versions or generations of an [`EntityIndex`].
- [`EntityIndex`](#entityindex) - This represents the index of an [`Entity`] within the [`Entities`] array.
- [`EntityLocation`](#entitylocation) - A location of an entity in an archetype.
- [`EntityValidButNotSpawnedError`](#entityvalidbutnotspawnederror) - An error that occurs when a specified [`Entity`] is certain to be valid and is expected to be spawned but is not spawned yet.
- [`InvalidEntityError`](#invalidentityerror) - An error that occurs when a specified [`Entity`] does not exist in the entity id space.

**Enums**

- [`EntityNotSpawnedError`](#entitynotspawnederror) - An error that occurs when a specified [`Entity`] is expected to be valid and spawned but is not.
- [`SpawnError`](#spawnerror) - An error that occurs when a specified [`Entity`] can not be spawned.

---

## bevy_ecs::entity::AllocEntitiesIterator

*Struct*

An [`Iterator`] returning a sequence of unique [`Entity`] values from [`Entities`].
Dropping this will still retain the entities as allocated; this is effectively a leak.
To prevent this, ensure the iterator is exhausted before dropping it.

**Generic Parameters:**
- 'a

**Traits:** FusedIterator, EntitySetIterator, ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## bevy_ecs::entity::Entities

*Struct*

[`Entities`] tracks all known [`EntityIndex`]s and their metadata.
This is like a base table of information all entities have.

**Methods:**

- `fn clear(self: & mut Self)` - Clears all entity information
- `fn get_spawned(self: &Self, entity: Entity) -> Result<EntityLocation, EntityNotSpawnedError>` - Returns the [`EntityLocation`] of an [`Entity`] if it is valid and spawned.
- `fn get(self: &Self, entity: Entity) -> Result<Option<EntityLocation>, InvalidEntityError>` - Returns the [`EntityLocation`] of an [`Entity`] if it is valid.
- `fn resolve_from_index(self: &Self, index: EntityIndex) -> Entity` - Get the [`Entity`] for the given [`EntityIndex`].
- `fn is_index_spawned(self: &Self, index: EntityIndex) -> bool` - Returns whether the entity at this `index` is spawned or not.
- `fn contains(self: &Self, entity: Entity) -> bool` - Returns true if the entity is valid.
- `fn contains_spawned(self: &Self, entity: Entity) -> bool` - Returns true if the entity is valid and is spawned.
- `fn check_can_spawn_at(self: &Self, entity: Entity) -> Result<(), SpawnError>` - Provides information regarding if `entity` may be safely spawned.
- `fn entity_get_spawned_or_despawned_by(self: &Self, entity: Entity) -> MaybeLocation<Option<&'static Location<'static>>>` - Try to get the source code location from which this entity has last been spawned or despawned.
- `fn entity_get_spawn_or_despawn_tick(self: &Self, entity: Entity) -> Option<Tick>` - Try to get the [`Tick`] at which this entity has last been spawned or despawned.
- `fn len(self: &Self) -> u32` - The count of currently allocated entity indices.
- `fn is_empty(self: &Self) -> bool` - Checks if any entity has been declared.
- `fn count_spawned(self: &Self) -> u32` - Counts the number of entity indices currently spawned.
- `fn any_spawned(self: &Self) -> bool` - Returns true if there are any entity indices currently spawned.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ecs::entity::Entity

*Struct*

Unique identifier for an entity in a [`World`].
Note that this is just an id, not the entity itself.
Further, the entity this id refers to may no longer exist in the [`World`].
For more information about entities, their ids, and how to use them, see the module [docs](crate::entity).

# Aliasing

Once an entity is despawned, it ceases to exist.
However, its [`Entity`] id is still present, and may still be contained in some data.
This becomes problematic because it is possible for a later entity to be spawned at the exact same id!
If this happens, which is rare but very possible, it will be logged.

Aliasing can happen without warning.
Holding onto a [`Entity`] id corresponding to an entity well after that entity was despawned can cause un-intuitive behavior for both ordering, and comparing in general.
To prevent these bugs, it is generally best practice to stop holding an [`Entity`] or [`EntityGeneration`] value as soon as you know it has been despawned.
If you must do otherwise, do not assume the [`Entity`] id corresponds to the same entity it originally did.
See [`EntityGeneration`]'s docs for more information about aliasing and why it occurs.

# Stability warning
For all intents and purposes, `Entity` should be treated as an opaque identifier. The internal bit
representation is liable to change from release to release as are the behaviors or performance
characteristics of any of its trait implementations (i.e. `Ord`, `Hash`, etc.). This means that changes in
`Entity`'s representation, though made readable through various functions on the type, are not considered
breaking changes under [SemVer].

In particular, directly serializing with `Serialize` and `Deserialize` make zero guarantee of long
term wire format compatibility. Changes in behavior will cause serialized `Entity` values persisted
to long term storage (i.e. disk, databases, etc.) will fail to deserialize upon being updated.

# Usage

This data type is returned by iterating a `Query` that has `Entity` as part of its query fetch type parameter ([learn more]).
It can also be obtained by calling [`EntityCommands::id`] or [`EntityWorldMut::id`].

```
# use bevy_ecs::prelude::*;
# #[derive(Component)]
# struct SomeComponent;
fn setup(mut commands: Commands) {
    // Calling `spawn` returns `EntityCommands`.
    let entity = commands.spawn(SomeComponent).id();
}

fn exclusive_system(world: &mut World) {
    // Calling `spawn` returns `EntityWorldMut`.
    let entity = world.spawn(SomeComponent).id();
}
#
# bevy_ecs::system::assert_is_system(setup);
# bevy_ecs::system::assert_is_system(exclusive_system);
```

It can be used to refer to a specific entity to apply [`EntityCommands`], or to call [`Query::get`] (or similar methods) to access its components.

```
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct Expired;
#
fn dispose_expired_food(mut commands: Commands, query: Query<Entity, With<Expired>>) {
    for food_entity in &query {
        commands.entity(food_entity).despawn();
    }
}
#
# bevy_ecs::system::assert_is_system(dispose_expired_food);
```

[learn more]: crate::system::Query#entity-id-access
[`EntityCommands::id`]: crate::system::EntityCommands::id
[`EntityWorldMut::id`]: crate::world::EntityWorldMut::id
[`EntityCommands`]: crate::system::EntityCommands
[`Query::get`]: crate::system::Query::get
[`World`]: crate::world::World
[SemVer]: https://semver.org/

**Methods:**

- `fn from_index_and_generation(index: EntityIndex, generation: EntityGeneration) -> Entity` - Creates a new instance with the given index and generation.
- `fn from_index(index: EntityIndex) -> Entity` - Creates a new entity ID with the specified `index` and an unspecified generation.
- `fn from_raw_u32(index: u32) -> Option<Entity>` - This is equivalent to [`from_index`](Self::from_index) except that it takes a `u32` instead of an [`EntityIndex`].
- `fn to_bits(self: Self) -> u64` - Convert to a form convenient for passing outside of rust.
- `fn from_bits(bits: u64) -> Self` - Reconstruct an `Entity` previously destructured with [`Entity::to_bits`].
- `fn try_from_bits(bits: u64) -> Option<Self>` - Reconstruct an `Entity` previously destructured with [`Entity::to_bits`].
- `fn index(self: Self) -> EntityIndex` - Return a transiently unique identifier.
- `fn index_u32(self: Self) -> u32` - Equivalent to `self.index().index()`. See [`Self::index`] for details.
- `fn generation(self: Self) -> EntityGeneration` - Returns the generation of this Entity's index. The generation is incremented each time an

**Traits:** EntityEquivalent, IterQueryData, FromTemplate, SingleEntityQueryData, ArchetypeQueryData, Copy, Eq, ReadOnlyQueryData

**Trait Implementations:**

- **MapEntities**
  - `fn map_entities<E>(self: & mut Self, entity_mapper: & mut E)`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(_: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(_world: UnsafeWorldCell<'w>, _state: &'s <Self as >::State, _last_run: Tick, _this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _archetype: &'w Archetype, _table: &Table)`
  - `fn set_table<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _table: &'w Table)`
  - `fn update_component_access(_state: &<Self as >::State, _access: & mut FilteredAccess)`
  - `fn init_nested_access(_state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(_world: & mut World)`
  - `fn get_state(_components: &Components) -> Option<()>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(_state: &<Self as >::State, _set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(_state: & mut <Self as >::State, _world: UnsafeWorldCell)`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn to_dynamic(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>, bevy_reflect::ReflectCloneError>`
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
  - `fn reflect_hash(self: &Self) -> ::core::option::Option<u64>`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **QueryData**
  - `fn shrink<'wlong, 'wshort, 's>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn fetch<'w, 's>(_state: &'s <Self as >::State, _fetch: & mut <Self as >::Fetch, entity: Entity, _table_row: TableRow) -> Option<<Self as >::Item>`
  - `fn iter_access(_state: &<Self as >::State) -> impl Trait`
- **ContiguousQueryData**
  - `fn fetch_contiguous<'w, 's>(_state: &'s <Self as >::State, _fetch: & mut <Self as >::Fetch, entities: &'w [Entity], range: Range<u32>) -> <Self as >::Contiguous`
- **ContainsEntity**
  - `fn entity(self: &Self) -> Entity`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **WorldEntityFetch**
  - `fn fetch_ref(self: Self, cell: UnsafeWorldCell) -> Result<<Self as >::Ref, EntityNotSpawnedError>`
  - `fn fetch_mut(self: Self, cell: UnsafeWorldCell) -> Result<<Self as >::Mut, EntityMutableFetchError>`
  - `fn fetch_deferred_mut(self: Self, cell: UnsafeWorldCell) -> Result<<Self as >::DeferredMut, EntityMutableFetchError>`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **SparseSetIndex**
  - `fn sparse_set_index(self: &Self) -> usize`
  - `fn get_sparse_set_index(value: usize) -> Self`
- **From**
  - `fn from(value: RemovedComponentEntity) -> Self`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **ReleaseStateQueryData**
  - `fn release_state<'w>(item: <Self as >::Item) -> <Self as >::Item`
- **RelationshipSourceCollection**
  - `fn new() -> Self`
  - `fn reserve(self: & mut Self, _: usize)`
  - `fn with_capacity(_capacity: usize) -> Self`
  - `fn add(self: & mut Self, entity: Entity) -> bool`
  - `fn remove(self: & mut Self, entity: Entity) -> bool`
  - `fn iter(self: &Self) -> <Self as >::SourceIter`
  - `fn len(self: &Self) -> usize`
  - `fn clear(self: & mut Self)`
  - `fn shrink_to_fit(self: & mut Self)`
  - `fn extend_from_iter<impl IntoIterator<Item = Entity>>(self: & mut Self, entities: impl Trait)`
  - `fn source_to_remove_before_add(self: &Self) -> Option<Entity>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Entity) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`



## bevy_ecs::entity::EntityAllocator

*Struct*

Allocates [`Entity`] ids uniquely.
This is used in [`World::spawn_at`](crate::world::World::spawn_at) and [`World::despawn_no_free`](crate::world::World::despawn_no_free) to track entity ids no longer in use.
Allocating is fully concurrent and can be done from multiple threads.

Conceptually, this is a collection of [`Entity`] ids who's [`EntityIndex`] is despawned and who's [`EntityGeneration`] is the most recent.
See the module docs for how these ids and this allocator participate in the life cycle of an entity.

**Methods:**

- `fn build_remote_allocator(self: &Self) -> RemoteAllocator` - Builds a new remote allocator that hooks into this [`EntityAllocator`].
- `fn has_remote_allocator(self: &Self, allocator: &RemoteAllocator) -> bool` - Returns `true` when the `allocator` is connected to this [`EntityAllocator`]
- `fn free(self: & mut Self, freed: Entity)` - This allows `freed` to be retrieved from [`alloc`](Self::alloc), etc.
- `fn free_many(self: & mut Self, freed: &[Entity])` - This allows `freed` to be retrieved from [`alloc`](Self::alloc), etc.
- `fn alloc(self: &Self) -> Entity` - Allocates some [`Entity`].
- `fn alloc_many(self: &Self, count: u32) -> AllocEntitiesIterator` - A more efficient way of calling [`alloc`](Self::alloc) repeatedly `count` times.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_ecs::entity::EntityGeneration

*Struct*

This tracks different versions or generations of an [`EntityIndex`].
Importantly, this can wrap, meaning each generation is not necessarily unique per [`EntityIndex`].

This should be treated as a opaque identifier, and its internal representation may be subject to change.

# Aliasing

Internally [`EntityGeneration`] wraps a `u32`, so it can't represent *every* possible generation.
Eventually, generations can (and do) wrap or alias.
This can cause [`Entity`] and [`EntityGeneration`] values to be equal while still referring to different conceptual entities.
This can cause some surprising behavior:

```
# use bevy_ecs::entity::EntityGeneration;
let (aliased, did_alias) = EntityGeneration::FIRST.after_versions(1u32 << 31).after_versions_and_could_alias(1u32 << 31);
assert!(did_alias);
assert!(EntityGeneration::FIRST == aliased);
```

This can cause some unintended side effects.
See [`Entity`] docs for practical concerns and how to minimize any risks.

**Tuple Struct**: `()`

**Methods:**

- `fn to_bits(self: Self) -> u32` - Gets some bits that represent this value.
- `fn from_bits(bits: u32) -> Self` - Reconstruct an [`EntityGeneration`] previously destructured with [`EntityGeneration::to_bits`].
- `fn after_versions(self: Self, versions: u32) -> Self` - Returns the [`EntityGeneration`] that would result from this many more `versions` of the corresponding [`EntityIndex`] from passing.
- `fn after_versions_and_could_alias(self: Self, versions: u32) -> (Self, bool)` - Identical to [`after_versions`](Self::after_versions) but also returns a `bool` indicating if,
- `fn cmp_approx(self: &Self, other: &Self) -> core::cmp::Ordering` - Compares two generations.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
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
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn to_dynamic(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>, bevy_reflect::ReflectCloneError>`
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
  - `fn reflect_hash(self: &Self) -> ::core::option::Option<u64>`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Display**
  - `fn fmt(self: &Self, __derive_more_f: & mut derive_more::core::fmt::Formatter) -> derive_more::core::fmt::Result`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`



## bevy_ecs::entity::EntityIndex

*Struct*

This represents the index of an [`Entity`] within the [`Entities`] array.
This is a lighter weight version of [`Entity`].

This is a unique identifier for an entity in the world.
This differs from [`Entity`] in that [`Entity`] is unique for all entities total (unless the [`Entity::generation`] wraps),
but this is only unique for entities that are active.

This can be used over [`Entity`] to improve performance in some cases,
but improper use can cause this to identify a different entity than intended.
Use with caution.

**Tuple Struct**: `()`

**Methods:**

- `fn new(index: NonMaxU32) -> Self` - Constructs a new [`EntityIndex`] from its index.
- `fn from_raw_u32(index: u32) -> Option<Self>` - Equivalent to [`new`](Self::new) except that it takes a `u32` instead of a `NonMaxU32`.
- `fn index(self: Self) -> u32` - Gets the index of the entity.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn to_dynamic(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>, bevy_reflect::ReflectCloneError>`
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
  - `fn reflect_hash(self: &Self) -> ::core::option::Option<u64>`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Display**
  - `fn fmt(self: &Self, __derive_more_f: & mut derive_more::core::fmt::Formatter) -> derive_more::core::fmt::Result`
- **SparseSetIndex**
  - `fn sparse_set_index(self: &Self) -> usize`
  - `fn get_sparse_set_index(value: usize) -> Self`



## bevy_ecs::entity::EntityLocation

*Struct*

A location of an entity in an archetype.

**Fields:**
- `archetype_id: crate::ArchetypeId` - The ID of the [`Archetype`] the [`Entity`] belongs to.
- `archetype_row: crate::ArchetypeRow` - The index of the [`Entity`] within its [`Archetype`].
- `table_id: crate::TableId` - The ID of the [`Table`] the [`Entity`] belongs to.
- `table_row: crate::TableRow` - The index of the [`Entity`] within its [`Table`].

**Traits:** Copy, IterQueryData, SingleEntityQueryData, ArchetypeQueryData, ReadOnlyQueryData

**Trait Implementations:**

- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, _state: &'s <Self as >::State, _last_run: Tick, _this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _archetype: &'w Archetype, _table: &Table)`
  - `fn set_table<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _table: &'w Table)`
  - `fn update_component_access(_state: &<Self as >::State, _access: & mut FilteredAccess)`
  - `fn init_nested_access(_state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(_world: & mut World)`
  - `fn get_state(_components: &Components) -> Option<()>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(_state: &<Self as >::State, _set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(_state: & mut <Self as >::State, _world: UnsafeWorldCell)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **QueryData**
  - `fn shrink<'wlong, 'wshort, 's>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn fetch<'w, 's>(_state: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, _table_row: TableRow) -> Option<<Self as >::Item>`
  - `fn iter_access(_state: &<Self as >::State) -> impl Trait`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **ReleaseStateQueryData**
  - `fn release_state<'w>(item: <Self as >::Item) -> <Self as >::Item`



## bevy_ecs::entity::EntityNotSpawnedError

*Enum*

An error that occurs when a specified [`Entity`] is expected to be valid and spawned but is not.
Represents an error of either [`InvalidEntityError`] (when the entity is invalid) or [`EntityValidButNotSpawnedError`] (when the [`EntityGeneration`] is correct but the [`EntityIndex`] is not spawned).

**Variants:**
- `Invalid(InvalidEntityError)` - The entity was invalid.
- `ValidButNotSpawned(EntityValidButNotSpawnedError)` - The entity was valid but was not spawned.

**Methods:**

- `fn entity(self: &Self) -> Entity` - The entity that did not exist or was not spawned.

**Traits:** Copy, Eq

**Trait Implementations:**

- **From**
  - `fn from(source: EntityValidButNotSpawnedError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: InvalidEntityError) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_ecs::entity::EntityValidButNotSpawnedError

*Struct*

An error that occurs when a specified [`Entity`] is certain to be valid and is expected to be spawned but is not spawned yet.
This includes when an [`EntityIndex`] is requested but is not spawned, since each index always corresponds to exactly one valid entity.

**Fields:**
- `entity: Entity` - The entity's ID.
- `location: crate::MaybeLocation<&'static core::panic::Location<'static>>` - The location of what last despawned the entity.

**Traits:** Error, Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ecs::entity::InvalidEntityError

*Struct*

An error that occurs when a specified [`Entity`] does not exist in the entity id space.
See [module](crate::entity) docs for more about entity validity.

**Fields:**
- `entity: Entity` - The entity's ID.
- `current_generation: EntityGeneration` - The generation of the [`EntityIndex`], which did not match the requested entity.

**Traits:** Eq, Copy, Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ecs::entity::SpawnError

*Enum*

An error that occurs when a specified [`Entity`] can not be spawned.

**Variants:**
- `Invalid(InvalidEntityError)` - The [`Entity`] to spawn was invalid.
- `AlreadySpawned` - The [`Entity`] to spawn was already spawned.

**Traits:** Error, Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## Module: hash_map

Contains the [`EntityEquivalentHashMap`] type, a [`HashMap`] pre-configured to use [`EntityHash`] hashing.

This module is a lightweight wrapper around Bevy's [`HashMap`] that is more performant for [`Entity`] keys.



## Module: hash_set

Contains the [`EntityEquivalentHashSet`] type, a [`HashSet`] pre-configured to use [`EntityHash`] hashing.

This module is a lightweight wrapper around Bevy's [`HashSet`] that is more performant for [`Entity`] keys.



## Module: index_map

Contains the [`EntityEquivalentIndexMap`] type, an [`IndexMap`] pre-configured to use [`EntityHash`] hashing.

This module is a lightweight wrapper around `indexmap`'s [`IndexMap`] that is more performant for [`Entity`] keys.



## Module: index_set

Contains the [`EntityEquivalentIndexSet`] type, a [`IndexSet`] pre-configured to use [`EntityHash`] hashing.

This module is a lightweight wrapper around `indexmap`'ss [`IndexSet`] that is more performant for [`Entity`] keys.



## Module: unique_array

A wrapper around entity arrays with a uniqueness invariant.



## Module: unique_slice

A wrapper around entity slices with a uniqueness invariant.



## Module: unique_vec

A wrapper around entity [`Vec`]s with a uniqueness invariant.



