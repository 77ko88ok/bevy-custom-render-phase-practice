**bevy_ecs > name**

# Module: name

## Contents

**Structs**

- [`HashedStr`](#hashedstr) - A wrapper over Hashed. This exists to make Name("value".into()) possible, which plays nicely with contexts like the `bsn!` macro.
- [`Name`](#name) - Component used to identify an entity. Stores a hash for faster comparisons.
- [`NameOrEntity`](#nameorentity) - Convenient query for giving a human friendly name to an entity.
- [`NameOrEntityItem`](#nameorentityitem) - Automatically generated [`WorldQuery`](bevy_ecs::query::WorldQuery) item type for [`NameOrEntity`], returned when iterating over query results.

---

## bevy_ecs::name::HashedStr

*Struct*

A wrapper over Hashed. This exists to make Name("value".into()) possible, which plays nicely with contexts like the `bsn!` macro.

**Tuple Struct**: `()`

**Trait Implementations:**

- **From**
  - `fn from(value: String) -> Self`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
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
- **From**
  - `fn from(value: &'static str) -> Self`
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



## bevy_ecs::name::Name

*Struct*

Component used to identify an entity. Stores a hash for faster comparisons.

The hash is eagerly re-computed upon each update to the name.

[`Name`] should not be treated as a globally unique identifier for entities,
as multiple entities can have the same name.  [`Entity`] should be
used instead as the default unique identifier.

**Tuple Struct**: `(HashedStr)`

**Methods:**

- `fn new<impl Into<Cow<'static, str>>>(name: impl Trait) -> Self` - Creates a new [`Name`] from any string-like type.
- `fn set<impl Into<Cow<'static, str>>>(self: & mut Self, name: impl Trait)` - Sets the entity's name.
- `fn mutate<impl FnOnce(&mut String)>(self: & mut Self, func: impl Trait)` - Updates the name of the entity in place.
- `fn as_str(self: &Self) -> &str` - Gets the name of the entity as a `&str`.
- `fn pre_hash(self: &Self) -> u64` - Get the precomputed hash of this names string, useful for raw entry operations on [`PreHashMap`](bevy_utils::PreHashMap)

**Traits:** Eq

**Trait Implementations:**

- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **From**
  - `fn from(name: String) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **AsRef**
  - `fn as_ref(self: &Self) -> &str`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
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
  - `fn reflect_hash(self: &Self) -> ::core::option::Option<u64>`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Default**
  - `fn default() -> Self`
- **From**
  - `fn from(name: &'static str) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_ecs::name::NameOrEntity

*Struct*

Convenient query for giving a human friendly name to an entity.

```
# use bevy_ecs::prelude::*;
# #[derive(Component)] pub struct Score(f32);
fn increment_score(mut scores: Query<(NameOrEntity, &mut Score)>) {
    for (name, mut score) in &mut scores {
        score.0 += 1.0;
        if score.0.is_nan() {
            log::error!("Score for {name} is invalid");
        }
    }
}
# bevy_ecs::system::assert_is_system(increment_score);
```

# Implementation

The `Display` impl for `NameOrEntity` returns the `Name` where there is one
or {index}v{generation} for entities without one.

**Fields:**
- `name: Option<&'static Name>` - A [`Name`] that the entity might have that is displayed if available.
- `entity: crate::entity::Entity` - The unique identifier of the entity as a fallback.

**Traits:** IterQueryData, ReadOnlyQueryData, SingleEntityQueryData, ArchetypeQueryData

**Trait Implementations:**

- **WorldQuery**
  - `fn shrink_fetch<'__wlong, '__wshort>(fetch: <NameOrEntity as bevy_ecs::query::WorldQuery>::Fetch) -> <NameOrEntity as bevy_ecs::query::WorldQuery>::Fetch`
  - `fn init_fetch<'__w, '__s>(_world: bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell<'__w>, state: &'__s <Self as >::State, _last_run: bevy_ecs::change_detection::Tick, _this_run: bevy_ecs::change_detection::Tick) -> <Self as bevy_ecs::query::WorldQuery>::Fetch`
  - `fn set_archetype<'__w, '__s>(_fetch: & mut <Self as bevy_ecs::query::WorldQuery>::Fetch, _state: &'__s <Self as >::State, _archetype: &'__w bevy_ecs::archetype::Archetype, _table: &'__w bevy_ecs::storage::Table)` - SAFETY: we call `set_archetype` for each member that implements `Fetch`
  - `fn set_table<'__w, '__s>(_fetch: & mut <Self as bevy_ecs::query::WorldQuery>::Fetch, _state: &'__s <Self as >::State, _table: &'__w bevy_ecs::storage::Table)` - SAFETY: we call `set_table` for each member that implements `Fetch`
  - `fn update_component_access(state: &<Self as >::State, _access: & mut bevy_ecs::query::FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, _system_name: ::core::option::Option<&str>, _component_access_set: & mut bevy_ecs::query::FilteredAccessSet, _world: bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell)`
  - `fn init_state(world: & mut bevy_ecs::world::World) -> NameOrEntityState`
  - `fn get_state(components: &bevy_ecs::component::Components) -> ::core::option::Option<NameOrEntityState>`
  - `fn matches_component_set<impl ::core::ops::Fn(bevy_ecs::component::ComponentId) -> bool>(state: &<Self as >::State, _set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(_state: & mut <Self as >::State, _world: bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell)`
- **ReleaseStateQueryData**
  - `fn release_state<'__w>(_item: <Self as >::Item) -> <Self as >::Item`
- **QueryData**
  - `fn shrink<'__wlong, '__wshort, '__s>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn provide_extra_access(state: & mut <Self as >::State, access: & mut bevy_ecs::query::Access, available_access: &bevy_ecs::query::Access)`
  - `fn fetch<'__w, '__s>(_state: &'__s <Self as >::State, _fetch: & mut <Self as bevy_ecs::query::WorldQuery>::Fetch, _entity: bevy_ecs::entity::Entity, _table_row: bevy_ecs::storage::TableRow) -> ::core::option::Option<<Self as >::Item>` - SAFETY: we call `fetch` for each member that implements `Fetch`.
  - `fn iter_access(_state: &<Self as >::State) -> impl Trait`



## bevy_ecs::name::NameOrEntityItem

*Struct*

Automatically generated [`WorldQuery`](bevy_ecs::query::WorldQuery) item type for [`NameOrEntity`], returned when iterating over query results.

**Generic Parameters:**
- '__w
- '__s

**Fields:**
- `name: <Option<&'static Name> as bevy_ecs::query::QueryData>::Item` - A [`Name`] that the entity might have that is displayed if available.
- `entity: <crate::entity::Entity as bevy_ecs::query::QueryData>::Item` - The unique identifier of the entity as a fallback.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



