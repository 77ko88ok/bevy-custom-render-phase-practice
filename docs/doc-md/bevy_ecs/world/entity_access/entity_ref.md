**bevy_ecs > world > entity_access > entity_ref**

# Module: world::entity_access::entity_ref

## Contents

**Structs**

- [`EntityRef`](#entityref) - A read-only reference to a particular [`Entity`] and all of its components.

---

## bevy_ecs::world::entity_access::entity_ref::EntityRef

*Struct*

A read-only reference to a particular [`Entity`] and all of its components.

# Examples

Read-only access disjoint with mutable access.

```
# use bevy_ecs::prelude::*;
# #[derive(Component)] pub struct A;
# #[derive(Component)] pub struct B;
fn disjoint_system(
    query1: Query<&mut A>,
    query2: Query<EntityRef, Without<A>>,
) {
    // ...
}
# bevy_ecs::system::assert_is_system(disjoint_system);
```

**Generic Parameters:**
- 'w

**Methods:**

- `fn into_filtered(self: Self) -> FilteredEntityRef<'w, 'static>` - Consumes `self` and returns a [`FilteredEntityRef`] which has read-only
- `fn id(self: &Self) -> Entity` - Returns the [ID](Entity) of the current entity.
- `fn location(self: &Self) -> EntityLocation` - Gets metadata indicating the location where the current entity is stored.
- `fn archetype(self: &Self) -> &Archetype` - Returns the archetype that the current entity belongs to.
- `fn contains<T>(self: &Self) -> bool` - Returns `true` if the current entity has a component of type `T`.
- `fn contains_id(self: &Self, component_id: ComponentId) -> bool` - Returns `true` if the current entity has a component identified by `component_id`.
- `fn contains_type_id(self: &Self, type_id: TypeId) -> bool` - Returns `true` if the current entity has a component with the type identified by `type_id`.
- `fn get<T>(self: &Self) -> Option<&'w T>` - Gets access to the component of type `T` for the current entity.
- `fn get_ref<T>(self: &Self) -> Option<Ref<'w, T>>` - Gets access to the component of type `T` for the current entity,
- `fn get_change_ticks<T>(self: &Self) -> Option<ComponentTicks>` - Retrieves the change ticks for the given component. This can be useful for implementing change
- `fn get_changed_by<T>(self: &Self) -> Option<MaybeLocation>` - Get the [`MaybeLocation`] from where the given [`Component`] was last changed from.
- `fn get_change_ticks_by_id(self: &Self, component_id: ComponentId) -> Option<ComponentTicks>` - Retrieves the change ticks for the given [`ComponentId`]. This can be useful for implementing change
- `fn get_by_id<F>(self: &Self, component_ids: F) -> Result<<F as >::Ref, EntityComponentError>` - Returns untyped read-only reference(s) to component(s) for the
- `fn components<Q>(self: &Self) -> <Q as >::Item` - Returns read-only components for the current entity that match the query `Q`.
- `fn get_components<Q>(self: &Self) -> Result<<Q as >::Item, QueryAccessError>` - Returns read-only components for the current entity that match the query `Q`,
- `fn spawned_by(self: &Self) -> MaybeLocation` - Returns the source code location from which this entity has been spawned.
- `fn spawn_tick(self: &Self) -> Tick` - Returns the [`Tick`] at which this entity has been spawned.

**Traits:** Eq, SingleEntityQueryData, ArchetypeQueryData, IterQueryData, EntityEquivalent, ReadOnlyQueryData, Copy

**Trait Implementations:**

- **ReleaseStateQueryData**
  - `fn release_state<'w>(item: <Self as >::Item) -> <Self as >::Item`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **TryFrom**
  - `fn try_from(entity: FilteredEntityRef<'a>) -> Result<Self, <Self as >::Error>`
- **TryFrom**
  - `fn try_from(entity: &FilteredEntityRef<'a>) -> Result<Self, <Self as >::Error>`
- **TryFrom**
  - `fn try_from(entity: FilteredEntityMut<'a>) -> Result<Self, <Self as >::Error>`
- **TryFrom**
  - `fn try_from(entity: &'a FilteredEntityMut) -> Result<Self, <Self as >::Error>`
- **ContainsEntity**
  - `fn entity(self: &Self) -> Entity`
- **From**
  - `fn from(entity: &'a EntityMut) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>` - [`EntityRef`]'s comparison trait implementations match the underlying [`Entity`],
- **From**
  - `fn from(entity: EntityWorldMut<'w>) -> EntityRef<'w>`
- **QueryData**
  - `fn shrink<'wlong, 'wshort, 's>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn fetch<'w, 's>(_state: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, _table_row: TableRow) -> Option<<Self as >::Item>`
  - `fn iter_access(_state: &<Self as >::State) -> impl Trait`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **From**
  - `fn from(entity: &'a EntityWorldMut) -> Self`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, _state: &'s <Self as >::State, last_run: Tick, this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _archetype: &'w Archetype, _table: &Table)`
  - `fn set_table<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _table: &'w Table)`
  - `fn update_component_access(_state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(_state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(_world: & mut World)`
  - `fn get_state(_components: &Components) -> Option<()>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(_state: &<Self as >::State, _set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(_state: & mut <Self as >::State, _world: UnsafeWorldCell)`
- **From**
  - `fn from(entity: EntityMut<'w>) -> Self`



