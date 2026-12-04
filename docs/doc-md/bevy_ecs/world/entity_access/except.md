**bevy_ecs > world > entity_access > except**

# Module: world::entity_access::except

## Contents

**Structs**

- [`EntityMutExcept`](#entitymutexcept) - Provides mutable access to all components of an entity, with the exception
- [`EntityRefExcept`](#entityrefexcept) - Provides read-only access to a single entity and all its components, save

---

## bevy_ecs::world::entity_access::except::EntityMutExcept

*Struct*

Provides mutable access to all components of an entity, with the exception
of an explicit set.

This is a rather niche type that should only be used if you need access to
*all* components of an entity, while still allowing you to consult other
queries that might match entities that this query also matches. If you don't
need access to all components, prefer a standard query with a
[`Without`](`crate::query::Without`) filter.

**Generic Parameters:**
- 'w
- 's
- B

**Methods:**

- `fn id(self: &Self) -> Entity` - Returns the [ID](Entity) of the current entity.
- `fn reborrow(self: & mut Self) -> EntityMutExcept<'s, B>` - Returns a new instance with a shorter lifetime.
- `fn into_readonly(self: Self) -> EntityRefExcept<'w, 's, B>` - Consumes `self` and returns read-only access to all of the entity's
- `fn as_readonly(self: &Self) -> EntityRefExcept<'s, B>` - Gets read-only access to all of the entity's components, except for the
- `fn into_filtered(self: Self) -> FilteredEntityMut<'w, 's>` - Consumes `self` and returns a [`FilteredEntityMut`], which provides
- `fn as_unsafe_entity_cell(self: & mut Self) -> UnsafeEntityCell` - Get access to the underlying [`UnsafeEntityCell`]
- `fn get<C>(self: &Self) -> Option<&C>` - Gets access to the component of type `C` for the current entity. Returns
- `fn get_ref<C>(self: &Self) -> Option<Ref<C>>` - Gets access to the component of type `C` for the current entity,
- `fn get_mut<C>(self: & mut Self) -> Option<Mut<C>>` - Gets mutable access to the component of type `C` for the current entity.
- `fn spawned_by(self: &Self) -> MaybeLocation` - Returns the source code location from which this entity has been spawned.
- `fn spawn_tick(self: &Self) -> Tick` - Returns the [`Tick`] at which this entity has been spawned.
- `fn contains<T>(self: &Self) -> bool` - Returns `true` if the current entity has a component of type `T`.
- `fn contains_id(self: &Self, component_id: ComponentId) -> bool` - Returns `true` if the current entity has a component identified by `component_id`.
- `fn contains_type_id(self: &Self, type_id: TypeId) -> bool` - Returns `true` if the current entity has a component with the type identified by `type_id`.
- `fn get_by_id(self: &'w Self, component_id: ComponentId) -> Option<Ptr<'w>>` - Gets the component of the given [`ComponentId`] from the entity.
- `fn get_mut_by_id<F>(self: & mut Self, component_id: ComponentId) -> Option<MutUntyped>` - Gets a [`MutUntyped`] of the component of the given [`ComponentId`] from the entity.

**Traits:** EntityEquivalent, IterQueryData, SingleEntityQueryData, ArchetypeQueryData, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>` - [`EntityMutExcept`]'s comparison trait implementations match the underlying [`Entity`],
- **ContainsEntity**
  - `fn entity(self: &Self) -> Entity`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **QueryData**
  - `fn shrink<'wlong, 'wshort, 's>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn fetch<'w, 's>(access: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, _: TableRow) -> Option<<Self as >::Item>`
  - `fn iter_access(state: &<Self as >::State) -> impl Trait`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, _: &'s <Self as >::State, last_run: Tick, this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w, 's>(_: & mut <Self as >::Fetch, _: &'s <Self as >::State, _: &'w Archetype, _: &'w Table)`
  - `fn set_table<'w, 's>(_: & mut <Self as >::Fetch, _: &'s <Self as >::State, _: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, filtered_access: & mut FilteredAccess)`
  - `fn init_nested_access(_state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(_: &<Self as >::State, _: &impl Trait) -> bool`
  - `fn update_archetypes(_state: & mut <Self as >::State, _world: UnsafeWorldCell)`
- **From**
  - `fn from(entity: &'w  mut EntityMutExcept<'s, B>) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`



## bevy_ecs::world::entity_access::except::EntityRefExcept

*Struct*

Provides read-only access to a single entity and all its components, save
for an explicitly-enumerated set.

**Generic Parameters:**
- 'w
- 's
- B

**Methods:**

- `fn into_filtered(self: Self) -> FilteredEntityRef<'w, 's>` - Consumes `self` and returns a [`FilteredEntityRef`], which provides
- `fn id(self: &Self) -> Entity` - Returns the [ID](Entity) of the current entity.
- `fn get<C>(self: &Self) -> Option<&'w C>` - Gets access to the component of type `C` for the current entity. Returns
- `fn get_ref<C>(self: &Self) -> Option<Ref<'w, C>>` - Gets access to the component of type `C` for the current entity,
- `fn spawned_by(self: &Self) -> MaybeLocation` - Returns the source code location from which this entity has been spawned.
- `fn spawn_tick(self: &Self) -> Tick` - Returns the [`Tick`] at which this entity has been spawned.
- `fn get_by_id(self: &Self, component_id: ComponentId) -> Option<Ptr<'w>>` - Gets the component of the given [`ComponentId`] from the entity.
- `fn contains<T>(self: &Self) -> bool` - Returns `true` if the current entity has a component of type `T`.
- `fn contains_id(self: &Self, component_id: ComponentId) -> bool` - Returns `true` if the current entity has a component identified by `component_id`.
- `fn contains_type_id(self: &Self, type_id: TypeId) -> bool` - Returns `true` if the current entity has a component with the type identified by `type_id`.
- `fn get_change_ticks<T>(self: &Self) -> Option<ComponentTicks>` - Retrieves the change ticks for the given component. This can be useful for implementing change
- `fn get_change_ticks_by_id(self: &Self, component_id: ComponentId) -> Option<ComponentTicks>` - Retrieves the change ticks for the given [`ComponentId`]. This can be useful for implementing change

**Traits:** ArchetypeQueryData, Copy, Eq, ReadOnlyQueryData, EntityEquivalent, IterQueryData, SingleEntityQueryData

**Trait Implementations:**

- **ContainsEntity**
  - `fn entity(self: &Self) -> Entity`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **QueryData**
  - `fn shrink<'wlong, 'wshort, 's>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn fetch<'w, 's>(access: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, _: TableRow) -> Option<<Self as >::Item>`
  - `fn iter_access(state: &<Self as >::State) -> impl Trait`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, _: &'s <Self as >::State, last_run: Tick, this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w, 's>(_: & mut <Self as >::Fetch, _: &'s <Self as >::State, _: &'w Archetype, _: &'w Table)`
  - `fn set_table<'w, 's>(_: & mut <Self as >::Fetch, _: &'s <Self as >::State, _: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, filtered_access: & mut FilteredAccess)`
  - `fn init_nested_access(_state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(_: &<Self as >::State, _: &impl Trait) -> bool`
  - `fn update_archetypes(_state: & mut <Self as >::State, _world: UnsafeWorldCell)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>` - [`EntityRefExcept`]'s comparison trait implementations match the underlying [`Entity`],
- **From**
  - `fn from(entity: EntityMutExcept<'w, 's, B>) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **From**
  - `fn from(entity: &'w EntityMutExcept<'s, B>) -> Self`



