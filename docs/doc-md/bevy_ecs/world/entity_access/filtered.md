**bevy_ecs > world > entity_access > filtered**

# Module: world::entity_access::filtered

## Contents

**Structs**

- [`FilteredEntityMut`](#filteredentitymut) - Provides mutable access to a single entity and some of its components defined by the contained [`Access`].
- [`FilteredEntityRef`](#filteredentityref) - Provides read-only access to a single entity and some of its components defined by the contained [`Access`].
- [`UnsafeFilteredEntityMut`](#unsafefilteredentitymut) - Variant of [`FilteredEntityMut`] that can be used to create copies of a [`FilteredEntityMut`], as long

**Enums**

- [`TryFromFilteredError`](#tryfromfilterederror) - Error type returned by [`TryFrom`] conversions from filtered entity types

---

## bevy_ecs::world::entity_access::filtered::FilteredEntityMut

*Struct*

Provides mutable access to a single entity and some of its components defined by the contained [`Access`].

To define the access when used as a [`QueryData`](crate::query::QueryData),
use a [`QueryBuilder`](crate::query::QueryBuilder) or [`QueryParamBuilder`](crate::system::QueryParamBuilder).
The `FilteredEntityMut` must be the entire `QueryData`, and not nested inside a tuple with other data.

```
# use bevy_ecs::{prelude::*, world::FilteredEntityMut};
#
# #[derive(Component)]
# struct A;
#
# let mut world = World::new();
# world.spawn(A);
#
// This gives the `FilteredEntityMut` access to `&mut A`.
let mut query = QueryBuilder::<FilteredEntityMut>::new(&mut world)
    .data::<&mut A>()
    .build();

let mut filtered_entity: FilteredEntityMut = query.single_mut(&mut world).unwrap();
let component: Mut<A> = filtered_entity.get_mut().unwrap();
```

Also see [`UnsafeFilteredEntityMut`] for a way to bypass borrow-checker restrictions.

**Generic Parameters:**
- 'w
- 's

**Methods:**

- `fn reborrow(self: & mut Self) -> FilteredEntityMut<'s>` - Returns a new instance with a shorter lifetime.
- `fn into_readonly(self: Self) -> FilteredEntityRef<'w, 's>` - Consumes `self` and returns read-only access to all of the entity's
- `fn as_readonly(self: &Self) -> FilteredEntityRef<'s>` - Gets read-only access to all of the entity's components.
- `fn try_into_all(self: Self) -> Result<EntityMut<'w>, TryFromFilteredError>` - Consumes self and returns mutable access to the entity and *all* of
- `fn as_unsafe_entity_cell(self: & mut Self) -> UnsafeEntityCell` - Get access to the underlying [`UnsafeEntityCell`].
- `fn id(self: &Self) -> Entity` - Returns the [ID](Entity) of the current entity.
- `fn location(self: &Self) -> EntityLocation` - Gets metadata indicating the location where the current entity is stored.
- `fn archetype(self: &Self) -> &Archetype` - Returns the archetype that the current entity belongs to.
- `fn access(self: &Self) -> &Access` - Returns a reference to the underlying [`Access`].
- `fn contains<T>(self: &Self) -> bool` - Returns `true` if the current entity has a component of type `T`.
- `fn contains_id(self: &Self, component_id: ComponentId) -> bool` - Returns `true` if the current entity has a component identified by `component_id`.
- `fn contains_type_id(self: &Self, type_id: TypeId) -> bool` - Returns `true` if the current entity has a component with the type identified by `type_id`.
- `fn get<T>(self: &Self) -> Option<&T>` - Gets access to the component of type `T` for the current entity.
- `fn get_ref<T>(self: &Self) -> Option<Ref<T>>` - Gets access to the component of type `T` for the current entity,
- `fn get_mut<T>(self: & mut Self) -> Option<Mut<T>>` - Gets mutable access to the component of type `T` for the current entity.
- `fn get_mut_unchecked<T>(self: &Self) -> Option<Mut<T>>` - Gets mutable access to the component of type `T` for the current entity.
- `fn into_mut<T>(self: Self) -> Option<Mut<'w, T>>` - Consumes self and gets mutable access to the component of type `T`
- `fn into_mut_assume_mutable<T>(self: Self) -> Option<Mut<'w, T>>` - Consumes self and gets mutable access to the component of type `T`
- `fn into_mut_by_id(self: Self, component_id: ComponentId) -> Option<MutUntyped<'w>>` - Consumes self and gets mutable access to the [`MutUntyped`] of `component_id` from the
- `fn get_change_ticks<T>(self: &Self) -> Option<ComponentTicks>` - Retrieves the change ticks for the given component. This can be useful for implementing change
- `fn get_change_ticks_by_id(self: &Self, component_id: ComponentId) -> Option<ComponentTicks>` - Retrieves the change ticks for the given [`ComponentId`]. This can be useful for implementing change
- `fn get_by_id(self: &Self, component_id: ComponentId) -> Option<Ptr>` - Gets the component of the given [`ComponentId`] from the entity.
- `fn get_mut_by_id(self: & mut Self, component_id: ComponentId) -> Option<MutUntyped>` - Gets a [`MutUntyped`] of the component of the given [`ComponentId`] from the entity.
- `fn get_mut_by_id_unchecked(self: &Self, component_id: ComponentId) -> Option<MutUntyped>` - Gets a [`MutUntyped`] of the component of the given [`ComponentId`] from the entity.
- `fn spawned_by(self: &Self) -> MaybeLocation` - Returns the source code location from which this entity has last been spawned.
- `fn spawn_tick(self: &Self) -> Tick` - Returns the [`Tick`] at which this entity has been spawned.

**Traits:** SingleEntityQueryData, ArchetypeQueryData, EntityEquivalent, IterQueryData, Eq

**Trait Implementations:**

- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, _state: &'s <Self as >::State, last_run: Tick, this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _: &'w Archetype, _table: &Table)`
  - `fn set_table<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, filtered_access: & mut FilteredAccess)`
  - `fn init_nested_access(_state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(_world: & mut World) -> <Self as >::State`
  - `fn get_state(_components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(_state: &<Self as >::State, _set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(_state: & mut <Self as >::State, _world: UnsafeWorldCell)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>` - [`FilteredEntityMut`]'s comparison trait implementations match the underlying [`Entity`],
- **From**
  - `fn from(entity: EntityWorldMut<'a>) -> Self`
- **From**
  - `fn from(entity: EntityMutExcept<'w, 's, B>) -> Self`
- **ContainsEntity**
  - `fn entity(self: &Self) -> Entity`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **From**
  - `fn from(entity: &'a  mut EntityWorldMut) -> Self`
- **From**
  - `fn from(entity: &'w  mut EntityMutExcept<'s, B>) -> Self`
- **From**
  - `fn from(entity: EntityMut<'a>) -> Self`
- **From**
  - `fn from(entity: &'w  mut FilteredEntityMut<'s>) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **QueryData**
  - `fn shrink<'wlong, 'wshort, 's>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn provide_extra_access(state: & mut <Self as >::State, access: & mut Access, available_access: &Access)`
  - `fn fetch<'w, 's>(access: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, _table_row: TableRow) -> Option<<Self as >::Item>`
  - `fn iter_access(state: &<Self as >::State) -> impl Trait`
- **From**
  - `fn from(entity: &'a  mut EntityMut) -> Self`



## bevy_ecs::world::entity_access::filtered::FilteredEntityRef

*Struct*

Provides read-only access to a single entity and some of its components defined by the contained [`Access`].

To define the access when used as a [`QueryData`](crate::query::QueryData),
use a [`QueryBuilder`](crate::query::QueryBuilder) or [`QueryParamBuilder`](crate::system::QueryParamBuilder).
The [`FilteredEntityRef`] must be the entire [`QueryData`](crate::query::QueryData), and not nested inside a tuple with other data.

```
# use bevy_ecs::{prelude::*, world::FilteredEntityRef};
#
# #[derive(Component)]
# struct A;
#
# let mut world = World::new();
# world.spawn(A);
#
// This gives the `FilteredEntityRef` access to `&A`.
let mut query = QueryBuilder::<FilteredEntityRef>::new(&mut world)
    .data::<&A>()
    .build();

let filtered_entity: FilteredEntityRef = query.single(&mut world).unwrap();
let component: &A = filtered_entity.get().unwrap();
```

**Generic Parameters:**
- 'w
- 's

**Methods:**

- `fn try_into_all(self: Self) -> Result<EntityRef<'w>, TryFromFilteredError>` - Consumes self and returns read-only access to the entity and *all* of
- `fn id(self: &Self) -> Entity` - Returns the [ID](Entity) of the current entity.
- `fn location(self: &Self) -> EntityLocation` - Gets metadata indicating the location where the current entity is stored.
- `fn archetype(self: &Self) -> &Archetype` - Returns the archetype that the current entity belongs to.
- `fn access(self: &Self) -> &Access` - Returns a reference to the underlying [`Access`].
- `fn contains<T>(self: &Self) -> bool` - Returns `true` if the current entity has a component of type `T`.
- `fn contains_id(self: &Self, component_id: ComponentId) -> bool` - Returns `true` if the current entity has a component identified by `component_id`.
- `fn contains_type_id(self: &Self, type_id: TypeId) -> bool` - Returns `true` if the current entity has a component with the type identified by `type_id`.
- `fn get<T>(self: &Self) -> Option<&'w T>` - Gets access to the component of type `T` for the current entity.
- `fn get_ref<T>(self: &Self) -> Option<Ref<'w, T>>` - Gets access to the component of type `T` for the current entity,
- `fn get_change_ticks<T>(self: &Self) -> Option<ComponentTicks>` - Retrieves the change ticks for the given component. This can be useful for implementing change
- `fn get_change_ticks_by_id(self: &Self, component_id: ComponentId) -> Option<ComponentTicks>` - Retrieves the change ticks for the given [`ComponentId`]. This can be useful for implementing change
- `fn get_by_id(self: &Self, component_id: ComponentId) -> Option<Ptr<'w>>` - Gets the component of the given [`ComponentId`] from the entity.
- `fn spawned_by(self: &Self) -> MaybeLocation` - Returns the source code location from which this entity has been spawned.
- `fn spawn_tick(self: &Self) -> Tick` - Returns the [`Tick`] at which this entity has been spawned.

**Traits:** IterQueryData, Copy, Eq, SingleEntityQueryData, ReadOnlyQueryData, ArchetypeQueryData, EntityEquivalent

**Trait Implementations:**

- **From**
  - `fn from(entity: &EntityRef<'a>) -> Self`
- **From**
  - `fn from(entity: &EntityRefExcept<'w, 's, B>) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **From**
  - `fn from(entity: EntityWorldMut<'a>) -> Self`
- **From**
  - `fn from(entity: &'a EntityMut) -> Self`
- **ContainsEntity**
  - `fn entity(self: &Self) -> Entity`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>` - [`FilteredEntityRef`]'s comparison trait implementations match the underlying [`Entity`],
- **From**
  - `fn from(entity: FilteredEntityMut<'w, 's>) -> Self`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, _state: &'s <Self as >::State, last_run: Tick, this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _: &'w Archetype, _table: &Table)`
  - `fn set_table<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, filtered_access: & mut FilteredAccess)`
  - `fn init_nested_access(_state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(_world: & mut World) -> <Self as >::State`
  - `fn get_state(_components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(_state: &<Self as >::State, _set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(_state: & mut <Self as >::State, _world: UnsafeWorldCell)`
- **From**
  - `fn from(entity: &'a EntityWorldMut) -> Self`
- **From**
  - `fn from(entity: EntityRef<'a>) -> Self`
- **From**
  - `fn from(entity: EntityRefExcept<'w, 's, B>) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **QueryData**
  - `fn shrink<'wlong, 'wshort, 's>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn provide_extra_access(state: & mut <Self as >::State, access: & mut Access, available_access: &Access)`
  - `fn fetch<'w, 's>(access: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, _table_row: TableRow) -> Option<<Self as >::Item>`
  - `fn iter_access(state: &<Self as >::State) -> impl Trait`
- **From**
  - `fn from(entity: &'w FilteredEntityMut<'s>) -> Self`
- **From**
  - `fn from(entity: EntityMut<'a>) -> Self`



## bevy_ecs::world::entity_access::filtered::TryFromFilteredError

*Enum*

Error type returned by [`TryFrom`] conversions from filtered entity types
([`FilteredEntityRef`]/[`FilteredEntityMut`]) to full-access entity types
([`EntityRef`]/[`EntityMut`]).

**Variants:**
- `MissingReadAllAccess` - Error indicating that the filtered entity does not have read access to
- `MissingWriteAllAccess` - Error indicating that the filtered entity does not have write access to

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_ecs::world::entity_access::filtered::UnsafeFilteredEntityMut

*Struct*

Variant of [`FilteredEntityMut`] that can be used to create copies of a [`FilteredEntityMut`], as long
as the user ensures that these won't cause aliasing violations.

This can be useful to mutably query multiple components from a single `FilteredEntityMut`.

### Example Usage

```
# use bevy_ecs::{prelude::*, world::{FilteredEntityMut, UnsafeFilteredEntityMut}};
#
# #[derive(Component)]
# struct A;
# #[derive(Component)]
# struct B;
#
# let mut world = World::new();
# world.spawn((A, B));
#
// This gives the `FilteredEntityMut` access to `&mut A` and `&mut B`.
let mut query = QueryBuilder::<FilteredEntityMut>::new(&mut world)
    .data::<(&mut A, &mut B)>()
    .build();

let mut filtered_entity: FilteredEntityMut = query.single_mut(&mut world).unwrap();
let unsafe_filtered_entity = UnsafeFilteredEntityMut::new_readonly(&filtered_entity);
// SAFETY: the original FilteredEntityMut accesses `&mut A` and the clone accesses `&mut B`, so no aliasing violations occur.
let mut filtered_entity_clone: FilteredEntityMut = unsafe { unsafe_filtered_entity.into_mut() };
let a: Mut<A> = filtered_entity.get_mut().unwrap();
let b: Mut<B> = filtered_entity_clone.get_mut().unwrap();
```

**Generic Parameters:**
- 'w
- 's

**Methods:**

- `fn new_readonly(filtered_entity_mut: &FilteredEntityMut<'w, 's>) -> Self` - Creates a [`UnsafeFilteredEntityMut`] that can be used to have multiple concurrent [`FilteredEntityMut`]s.
- `fn into_mut(self: Self) -> FilteredEntityMut<'w, 's>` - Returns a new instance of [`FilteredEntityMut`].

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



