**bevy_ecs > world > entity_access > entity_mut**

# Module: world::entity_access::entity_mut

## Contents

**Structs**

- [`EntityMut`](#entitymut) - Provides mutable access to a single entity and all of its components.

---

## bevy_ecs::world::entity_access::entity_mut::EntityMut

*Struct*

Provides mutable access to a single entity and all of its components.

Contrast with [`EntityWorldMut`], which allows adding and removing components,
despawning the entity, and provides mutable access to the entire world.
Because of this, `EntityWorldMut` cannot coexist with any other world accesses.

# Examples

Disjoint mutable access.

```
# use bevy_ecs::prelude::*;
# #[derive(Component)] pub struct A;
fn disjoint_system(
    query1: Query<EntityMut, With<A>>,
    query2: Query<EntityMut, Without<A>>,
) {
    // ...
}
# bevy_ecs::system::assert_is_system(disjoint_system);
```

[`EntityWorldMut`]: crate::world::EntityWorldMut

**Generic Parameters:**
- 'w

**Methods:**

- `fn reborrow(self: & mut Self) -> EntityMut` - Returns a new instance with a shorter lifetime.
- `fn into_readonly(self: Self) -> EntityRef<'w>` - Consumes `self` and returns read-only access to all of the entity's
- `fn as_readonly(self: &Self) -> EntityRef` - Gets read-only access to all of the entity's components.
- `fn into_filtered(self: Self) -> FilteredEntityMut<'w, 'static>` - Consumes `self` and returns a [`FilteredEntityMut`] which has mutable
- `fn as_unsafe_entity_cell(self: & mut Self) -> UnsafeEntityCell` - Get access to the underlying [`UnsafeEntityCell`].
- `fn id(self: &Self) -> Entity` - Returns the [ID](Entity) of the current entity.
- `fn location(self: &Self) -> EntityLocation` - Gets metadata indicating the location where the current entity is stored.
- `fn archetype(self: &Self) -> &Archetype` - Returns the archetype that the current entity belongs to.
- `fn contains<T>(self: &Self) -> bool` - Returns `true` if the current entity has a component of type `T`.
- `fn contains_id(self: &Self, component_id: ComponentId) -> bool` - Returns `true` if the current entity has a component identified by `component_id`.
- `fn contains_type_id(self: &Self, type_id: TypeId) -> bool` - Returns `true` if the current entity has a component with the type identified by `type_id`.
- `fn get<T>(self: &Self) -> Option<&T>` - Gets access to the component of type `T` for the current entity.
- `fn components<Q>(self: &Self) -> <Q as >::Item` - Returns read-only components for the current entity that match the query `Q`.
- `fn get_components<Q>(self: &Self) -> Result<<Q as >::Item, QueryAccessError>` - Returns read-only components for the current entity that match the query `Q`,
- `fn get_components_mut_unchecked<Q>(self: & mut Self) -> Result<<Q as >::Item, QueryAccessError>` - Returns components for the current entity that match the query `Q`,
- `fn get_components_mut<Q>(self: & mut Self) -> Result<<Q as >::Item, QueryAccessError>` - Returns components for the current entity that match the query `Q`.
- `fn into_components_mut_unchecked<Q>(self: Self) -> Result<<Q as >::Item, QueryAccessError>` - Consumes self and returns components for the current entity that match the query `Q` for the world lifetime `'w`,
- `fn into_components_mut<Q>(self: Self) -> Result<<Q as >::Item, QueryAccessError>` - Consumes self and returns components for the current entity that match the query `Q` for the world lifetime `'w`,
- `fn into_borrow<T>(self: Self) -> Option<&'w T>` - Consumes `self` and gets access to the component of type `T` with the
- `fn get_ref<T>(self: &Self) -> Option<Ref<T>>` - Gets access to the component of type `T` for the current entity,
- `fn into_ref<T>(self: Self) -> Option<Ref<'w, T>>` - Consumes `self` and gets access to the component of type `T` with world
- `fn get_mut<T>(self: & mut Self) -> Option<Mut<T>>` - Gets mutable access to the component of type `T` for the current entity.
- `fn get_mut_assume_mutable<T>(self: & mut Self) -> Option<Mut<T>>` - Gets mutable access to the component of type `T` for the current entity.
- `fn into_mut<T>(self: Self) -> Option<Mut<'w, T>>` - Consumes self and gets mutable access to the component of type `T`
- `fn into_mut_assume_mutable<T>(self: Self) -> Option<Mut<'w, T>>` - Gets mutable access to the component of type `T` for the current entity.
- `fn get_change_ticks<T>(self: &Self) -> Option<ComponentTicks>` - Retrieves the change ticks for the given component. This can be useful for implementing change
- `fn get_change_ticks_by_id(self: &Self, component_id: ComponentId) -> Option<ComponentTicks>` - Retrieves the change ticks for the given [`ComponentId`]. This can be useful for implementing change
- `fn get_by_id<F>(self: &Self, component_ids: F) -> Result<<F as >::Ref, EntityComponentError>` - Returns untyped read-only reference(s) to component(s) for the
- `fn into_borrow_by_id<F>(self: Self, component_ids: F) -> Result<<F as >::Ref, EntityComponentError>` - Consumes `self` and returns untyped read-only reference(s) to
- `fn get_mut_by_id<F>(self: & mut Self, component_ids: F) -> Result<<F as >::Mut, EntityComponentError>` - Returns untyped mutable reference(s) to component(s) for
- `fn get_mut_assume_mutable_by_id<F>(self: & mut Self, component_ids: F) -> Result<<F as >::Mut, EntityComponentError>` - Returns untyped mutable reference(s) to component(s) for
- `fn get_mut_by_id_unchecked<F>(self: &Self, component_ids: F) -> Result<<F as >::Mut, EntityComponentError>` - Returns untyped mutable reference to component for
- `fn get_mut_assume_mutable_by_id_unchecked<F>(self: &Self, component_ids: F) -> Result<<F as >::Mut, EntityComponentError>` - Returns untyped mutable reference to component for
- `fn into_mut_by_id<F>(self: Self, component_ids: F) -> Result<<F as >::Mut, EntityComponentError>` - Consumes `self` and returns untyped mutable reference(s)
- `fn into_mut_assume_mutable_by_id<F>(self: Self, component_ids: F) -> Result<<F as >::Mut, EntityComponentError>` - Consumes `self` and returns untyped mutable reference(s)
- `fn spawned_by(self: &Self) -> MaybeLocation` - Returns the source code location from which this entity has been spawned.
- `fn spawn_tick(self: &Self) -> Tick` - Returns the [`Tick`] at which this entity has been spawned.

**Traits:** ArchetypeQueryData, EntityEquivalent, IterQueryData, SingleEntityQueryData, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **From**
  - `fn from(entity: EntityWorldMut<'w>) -> Self`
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
- **ContainsEntity**
  - `fn entity(self: &Self) -> Entity`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>` - [`EntityMut`]'s comparison trait implementations match the underlying [`Entity`],
- **ReleaseStateQueryData**
  - `fn release_state<'w>(item: <Self as >::Item) -> <Self as >::Item`
- **From**
  - `fn from(entity: &'a  mut EntityWorldMut) -> Self`
- **From**
  - `fn from(entity: &'w  mut EntityMut) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **TryFrom**
  - `fn try_from(entity: FilteredEntityMut<'a>) -> Result<Self, <Self as >::Error>`
- **TryFrom**
  - `fn try_from(entity: &'a  mut FilteredEntityMut) -> Result<Self, <Self as >::Error>`
- **QueryData**
  - `fn shrink<'wlong, 'wshort, 's>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn fetch<'w, 's>(_state: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, _table_row: TableRow) -> Option<<Self as >::Item>`
  - `fn iter_access(_state: &<Self as >::State) -> impl Trait`



