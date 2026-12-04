**bevy_ecs > query > filter**

# Module: query::filter

## Contents

**Structs**

- [`Added`](#added) - A filter on a component that only retains results the first time after they have been added.
- [`Allow`](#allow) - Allows a query to contain entities with the component `T`, bypassing [`DefaultQueryFilters`].
- [`Changed`](#changed) - A filter on a component that only retains results the first time after they have been added or mutably dereferenced.
- [`Or`](#or) - A filter that tests if any of the given filters apply.
- [`Spawned`](#spawned) - A filter that only retains results the first time after the entity has been spawned.
- [`With`](#with) - Filter that selects entities with a component `T`.
- [`Without`](#without) - Filter that selects entities without a component `T`.

**Traits**

- [`ArchetypeFilter`](#archetypefilter) - A marker trait to indicate that the filter works at an archetype level.
- [`QueryFilter`](#queryfilter) - Types that filter the results of a [`Query`].

---

## bevy_ecs::query::filter::Added

*Struct*

A filter on a component that only retains results the first time after they have been added.

A common use for this filter is one-time initialization.

To retain all results without filtering but still check whether they were added after the
system last ran, use [`Ref<T>`](crate::change_detection::Ref).

**Note** that this includes changes that happened before the first time this `Query` was run.

# Deferred

Note, that entity modifications issued with [`Commands`](crate::system::Commands)
are visible only after deferred operations are applied, typically after the system
that queued them.

# Time complexity

`Added` is not [`ArchetypeFilter`], which practically means that
if the query (with `T` component filter) matches a million entities,
`Added<T>` filter will iterate over all of them even if none of them were just added.

For example, these two systems are roughly equivalent in terms of performance:

```
# use bevy_ecs::change_detection::{DetectChanges, Ref};
# use bevy_ecs::entity::Entity;
# use bevy_ecs::query::Added;
# use bevy_ecs::system::Query;
# use bevy_ecs_macros::Component;
# #[derive(Component)]
# struct MyComponent;
# #[derive(Component)]
# struct Transform;

fn system1(q: Query<&MyComponent, Added<Transform>>) {
    for item in &q { /* component added */ }
}

fn system2(q: Query<(&MyComponent, Ref<Transform>)>) {
    for item in &q {
        if item.1.is_added() { /* component added */ }
    }
}
```

# Examples

```
# use bevy_ecs::component::Component;
# use bevy_ecs::query::Added;
# use bevy_ecs::system::IntoSystem;
# use bevy_ecs::system::Query;
#
# #[derive(Component, Debug)]
# struct Name {};

fn print_add_name_component(query: Query<&Name, Added<Name>>) {
    for name in &query {
        println!("Named entity created: {:?}", name)
    }
}

# bevy_ecs::system::assert_is_system(print_add_name_component);
```

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Trait Implementations:**

- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, id: &'s ComponentId, last_run: Tick, this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w, 's>(fetch: & mut <Self as >::Fetch, component_id: &'s ComponentId, _archetype: &'w Archetype, table: &'w Table)`
  - `fn set_table<'w, 's>(fetch: & mut <Self as >::Fetch, component_id: &'s ComponentId, table: &'w Table)`
  - `fn update_component_access(id: &ComponentId, access: & mut FilteredAccess)`
  - `fn init_nested_access(_state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> ComponentId`
  - `fn get_state(components: &Components) -> Option<ComponentId>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(id: &ComponentId, set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(_state: & mut <Self as >::State, _world: UnsafeWorldCell)`
- **QueryFilter**
  - `fn filter_fetch(_state: &<Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, table_row: TableRow) -> bool`



## bevy_ecs::query::filter::Allow

*Struct*

Allows a query to contain entities with the component `T`, bypassing [`DefaultQueryFilters`].

[`DefaultQueryFilters`]: crate::entity_disabling::DefaultQueryFilters

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Trait Implementations:**

- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(_: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch(_: UnsafeWorldCell, _: &ComponentId, _: Tick, _: Tick)`
  - `fn set_archetype(_: & mut (), _: &ComponentId, _: &Archetype, _: &Table)`
  - `fn set_table(_: & mut (), _: &ComponentId, _: &Table)`
  - `fn update_component_access(id: &ComponentId, access: & mut FilteredAccess)`
  - `fn init_nested_access(_state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> ComponentId`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(_: &ComponentId, _: &impl Trait) -> bool`
  - `fn update_archetypes(_state: & mut <Self as >::State, _world: UnsafeWorldCell)`
- **QueryFilter**
  - `fn filter_fetch(_: &<Self as >::State, _: & mut <Self as >::Fetch, _: Entity, _: TableRow) -> bool`



## bevy_ecs::query::filter::ArchetypeFilter

*Trait*

A marker trait to indicate that the filter works at an archetype level.

This is needed to:
- implement [`ExactSizeIterator`] for [`QueryIter`](crate::query::QueryIter) that contains archetype-level filters.
- ensure table filtering for [`QueryContiguousIter`](crate::query::QueryContiguousIter).

The trait must only be implemented for filters where its corresponding [`QueryFilter::IS_ARCHETYPAL`]
is [`prim@true`]. As such, only the [`With`] and [`Without`] filters can implement the trait.
[Tuples](prim@tuple) and [`Or`] filters are automatically implemented with the trait only if its containing types
also implement the same trait.

[`Added`], [`Changed`] and [`Spawned`] work with entities, and therefore are not archetypal. As such
they do not implement [`ArchetypeFilter`].



## bevy_ecs::query::filter::Changed

*Struct*

A filter on a component that only retains results the first time after they have been added or mutably dereferenced.

A common use for this filter is avoiding redundant work when values have not changed.

**Note** that simply *mutably dereferencing* a component is considered a change ([`DerefMut`](std::ops::DerefMut)).
Bevy does not compare components to their previous values.

To retain all results without filtering but still check whether they were changed after the
system last ran, use [`Ref<T>`](crate::change_detection::Ref).

**Note** that this includes changes that happened before the first time this `Query` was run.

# Deferred

Note, that entity modifications issued with [`Commands`](crate::system::Commands)
(like entity creation or entity component addition or removal) are visible only
after deferred operations are applied, typically after the system that queued them.

# Time complexity

`Changed` is not [`ArchetypeFilter`], which practically means that
if query (with `T` component filter) matches million entities,
`Changed<T>` filter will iterate over all of them even if none of them were changed.

For example, these two systems are roughly equivalent in terms of performance:

```
# use bevy_ecs::change_detection::DetectChanges;
# use bevy_ecs::entity::Entity;
# use bevy_ecs::query::Changed;
# use bevy_ecs::system::Query;
# use bevy_ecs::world::Ref;
# use bevy_ecs_macros::Component;
# #[derive(Component)]
# struct MyComponent;
# #[derive(Component)]
# struct Transform;

fn system1(q: Query<&MyComponent, Changed<Transform>>) {
    for item in &q { /* component changed */ }
}

fn system2(q: Query<(&MyComponent, Ref<Transform>)>) {
    for item in &q {
        if item.1.is_changed() { /* component changed */ }
    }
}
```

# Examples

```
# use bevy_ecs::component::Component;
# use bevy_ecs::query::Changed;
# use bevy_ecs::system::IntoSystem;
# use bevy_ecs::system::Query;
#
# #[derive(Component, Debug)]
# struct Name {};
# #[derive(Component)]
# struct Transform {};

fn print_moving_objects_system(query: Query<&Name, Changed<Transform>>) {
    for name in &query {
        println!("Entity Moved: {:?}", name);
    }
}

# bevy_ecs::system::assert_is_system(print_moving_objects_system);
```

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Trait Implementations:**

- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, id: &'s ComponentId, last_run: Tick, this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w, 's>(fetch: & mut <Self as >::Fetch, component_id: &'s ComponentId, _archetype: &'w Archetype, table: &'w Table)`
  - `fn set_table<'w, 's>(fetch: & mut <Self as >::Fetch, component_id: &'s ComponentId, table: &'w Table)`
  - `fn update_component_access(id: &ComponentId, access: & mut FilteredAccess)`
  - `fn init_nested_access(_state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> ComponentId`
  - `fn get_state(components: &Components) -> Option<ComponentId>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(id: &ComponentId, set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(_state: & mut <Self as >::State, _world: UnsafeWorldCell)`
- **QueryFilter**
  - `fn filter_fetch(_state: &<Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, table_row: TableRow) -> bool`



## bevy_ecs::query::filter::Or

*Struct*

A filter that tests if any of the given filters apply.

This is useful for example if a system with multiple components in a query only wants to run
when one or more of the components have changed.

The `And` equivalent to this filter is a [`prim@tuple`] testing that all the contained filters
apply instead.

# Examples

```
# use bevy_ecs::component::Component;
# use bevy_ecs::entity::Entity;
# use bevy_ecs::query::Changed;
# use bevy_ecs::query::Or;
# use bevy_ecs::system::IntoSystem;
# use bevy_ecs::system::Query;
#
# #[derive(Component, Debug)]
# struct Color {};
# #[derive(Component)]
# struct Node {};
#
fn print_cool_entity_system(query: Query<Entity, Or<(Changed<Color>, Changed<Node>)>>) {
    for entity in &query {
        println!("Entity {} got a new style or color", entity);
    }
}
# bevy_ecs::system::assert_is_system(print_cool_entity_system);
```

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Traits:** ArchetypeFilter, ArchetypeFilter, ArchetypeFilter, ArchetypeFilter, ArchetypeFilter, ArchetypeFilter, ArchetypeFilter, ArchetypeFilter, ArchetypeFilter, ArchetypeFilter, ArchetypeFilter, ArchetypeFilter, ArchetypeFilter, ArchetypeFilter, ArchetypeFilter, ArchetypeFilter

**Trait Implementations:**

- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, last_run: Tick, this_run: Tick) -> <Self as >::Fetch`
  - `fn set_table<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, table: &'w Table)`
  - `fn set_archetype<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, archetype: &'w Archetype, table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(state: &<Self as >::State, set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, _world: UnsafeWorldCell)`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, last_run: Tick, this_run: Tick) -> <Self as >::Fetch`
  - `fn set_table<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, table: &'w Table)`
  - `fn set_archetype<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, archetype: &'w Archetype, table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(state: &<Self as >::State, set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, _world: UnsafeWorldCell)`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, last_run: Tick, this_run: Tick) -> <Self as >::Fetch`
  - `fn set_table<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, table: &'w Table)`
  - `fn set_archetype<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, archetype: &'w Archetype, table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(state: &<Self as >::State, set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, _world: UnsafeWorldCell)`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, last_run: Tick, this_run: Tick) -> <Self as >::Fetch`
  - `fn set_table<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, table: &'w Table)`
  - `fn set_archetype<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, archetype: &'w Archetype, table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(state: &<Self as >::State, set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, _world: UnsafeWorldCell)`
- **QueryFilter**
  - `fn filter_fetch(state: &<Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, table_row: TableRow) -> bool`
- **QueryFilter**
  - `fn filter_fetch(state: &<Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, table_row: TableRow) -> bool`
- **QueryFilter**
  - `fn filter_fetch(state: &<Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, table_row: TableRow) -> bool`
- **QueryFilter**
  - `fn filter_fetch(state: &<Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, table_row: TableRow) -> bool`
- **QueryFilter**
  - `fn filter_fetch(state: &<Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, table_row: TableRow) -> bool`
- **QueryFilter**
  - `fn filter_fetch(state: &<Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, table_row: TableRow) -> bool`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, last_run: Tick, this_run: Tick) -> <Self as >::Fetch`
  - `fn set_table<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, table: &'w Table)`
  - `fn set_archetype<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, archetype: &'w Archetype, table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(state: &<Self as >::State, set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, _world: UnsafeWorldCell)`
- **QueryFilter**
  - `fn filter_fetch(state: &<Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, table_row: TableRow) -> bool`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, last_run: Tick, this_run: Tick) -> <Self as >::Fetch`
  - `fn set_table<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, table: &'w Table)`
  - `fn set_archetype<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, archetype: &'w Archetype, table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(state: &<Self as >::State, set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, _world: UnsafeWorldCell)`
- **QueryFilter**
  - `fn filter_fetch(state: &<Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, table_row: TableRow) -> bool`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, last_run: Tick, this_run: Tick) -> <Self as >::Fetch`
  - `fn set_table<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, table: &'w Table)`
  - `fn set_archetype<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, archetype: &'w Archetype, table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(state: &<Self as >::State, set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, _world: UnsafeWorldCell)`
- **QueryFilter**
  - `fn filter_fetch(state: &<Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, table_row: TableRow) -> bool`
- **QueryFilter**
  - `fn filter_fetch(state: &<Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, table_row: TableRow) -> bool`
- **QueryFilter**
  - `fn filter_fetch(state: &<Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, table_row: TableRow) -> bool`
- **QueryFilter**
  - `fn filter_fetch(state: &<Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, table_row: TableRow) -> bool`
- **QueryFilter**
  - `fn filter_fetch(state: &<Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, table_row: TableRow) -> bool`
- **QueryFilter**
  - `fn filter_fetch(state: &<Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, table_row: TableRow) -> bool`
- **QueryFilter**
  - `fn filter_fetch(state: &<Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, table_row: TableRow) -> bool`
- **QueryFilter**
  - `fn filter_fetch(state: &<Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, table_row: TableRow) -> bool`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, last_run: Tick, this_run: Tick) -> <Self as >::Fetch`
  - `fn set_table<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, table: &'w Table)`
  - `fn set_archetype<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, archetype: &'w Archetype, table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(state: &<Self as >::State, set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, _world: UnsafeWorldCell)`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, last_run: Tick, this_run: Tick) -> <Self as >::Fetch`
  - `fn set_table<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, table: &'w Table)`
  - `fn set_archetype<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, archetype: &'w Archetype, table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(state: &<Self as >::State, set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, _world: UnsafeWorldCell)`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, last_run: Tick, this_run: Tick) -> <Self as >::Fetch`
  - `fn set_table<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, table: &'w Table)`
  - `fn set_archetype<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, archetype: &'w Archetype, table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(state: &<Self as >::State, set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, _world: UnsafeWorldCell)`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, last_run: Tick, this_run: Tick) -> <Self as >::Fetch`
  - `fn set_table<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, table: &'w Table)`
  - `fn set_archetype<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, archetype: &'w Archetype, table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(state: &<Self as >::State, set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, _world: UnsafeWorldCell)`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, last_run: Tick, this_run: Tick) -> <Self as >::Fetch`
  - `fn set_table<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, table: &'w Table)`
  - `fn set_archetype<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, archetype: &'w Archetype, table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(state: &<Self as >::State, set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, _world: UnsafeWorldCell)`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, last_run: Tick, this_run: Tick) -> <Self as >::Fetch`
  - `fn set_table<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, table: &'w Table)`
  - `fn set_archetype<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, archetype: &'w Archetype, table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(state: &<Self as >::State, set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, _world: UnsafeWorldCell)`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, last_run: Tick, this_run: Tick) -> <Self as >::Fetch`
  - `fn set_table<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, table: &'w Table)`
  - `fn set_archetype<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, archetype: &'w Archetype, table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(state: &<Self as >::State, set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, _world: UnsafeWorldCell)`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, last_run: Tick, this_run: Tick) -> <Self as >::Fetch`
  - `fn set_table<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, table: &'w Table)`
  - `fn set_archetype<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, archetype: &'w Archetype, table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(state: &<Self as >::State, set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, _world: UnsafeWorldCell)`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, last_run: Tick, this_run: Tick) -> <Self as >::Fetch`
  - `fn set_table<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, table: &'w Table)`
  - `fn set_archetype<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, archetype: &'w Archetype, table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(state: &<Self as >::State, set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, _world: UnsafeWorldCell)`



## bevy_ecs::query::filter::QueryFilter

*Trait*

Types that filter the results of a [`Query`].

There are many types that natively implement this trait:
- **Component filters.**
  [`With`] and [`Without`] filters can be applied to check if the queried entity does or does not contain a particular component.
- **Change detection filters.**
  [`Added`] and [`Changed`] filters can be applied to detect component changes to an entity.
- **Spawned filter.**
  [`Spawned`] filter can be applied to check if the queried entity was spawned recently.
- **`QueryFilter` tuples.**
  If every element of a tuple implements `QueryFilter`, then the tuple itself also implements the same trait.
  This enables a single `Query` to filter over multiple conditions.
  Due to the current lack of variadic generics in Rust, the trait has been implemented for tuples from 0 to 15 elements,
  but nesting of tuples allows infinite `QueryFilter`s.
- **Filter disjunction operator.**
  By default, tuples compose query filters in such a way that all conditions must be satisfied to generate a query item for a given entity.
  Wrapping a tuple inside an [`Or`] operator will relax the requirement to just one condition.

Implementing the trait manually can allow for a fundamentally new type of behavior.

Query design can be easily structured by deriving `QueryFilter` for custom types.
Despite the added complexity, this approach has several advantages over using `QueryFilter` tuples.
The most relevant improvements are:

- Reusability across multiple systems.
- Filters can be composed together to create a more complex filter.

This trait can only be derived for structs if each field also implements `QueryFilter`.

```
# use bevy_ecs::prelude::*;
# use bevy_ecs::{query::QueryFilter, component::Component};
#
# #[derive(Component)]
# struct ComponentA;
# #[derive(Component)]
# struct ComponentB;
# #[derive(Component)]
# struct ComponentC;
# #[derive(Component)]
# struct ComponentD;
# #[derive(Component)]
# struct ComponentE;
#
#[derive(QueryFilter)]
struct MyFilter<T: Component, P: Component> {
    // Field names are not relevant, since they are never manually accessed.
    with_a: With<ComponentA>,
    or_filter: Or<(With<ComponentC>, Added<ComponentB>)>,
    generic_tuple: (With<T>, Without<P>),
}

fn my_system(query: Query<Entity, MyFilter<ComponentD, ComponentE>>) {
    // ...
}
# bevy_ecs::system::assert_is_system(my_system);
```

[`Query`]: crate::system::Query

# Safety

The [`WorldQuery`] implementation must not take any mutable access.
This is the same safety requirement as [`ReadOnlyQueryData`](crate::query::ReadOnlyQueryData).

**Methods:**

- `IS_ARCHETYPAL`: Returns true if (and only if) this Filter relies strictly on archetypes to limit which
- `filter_fetch`: Returns true if the provided [`Entity`] and [`TableRow`] should be included in the query results.



## bevy_ecs::query::filter::Spawned

*Struct*

A filter that only retains results the first time after the entity has been spawned.

A common use for this filter is one-time initialization.

To retain all results without filtering but still check whether they were spawned after the
system last ran, use [`SpawnDetails`](crate::query::SpawnDetails) instead.

**Note** that this includes entities that spawned before the first time this Query was run.

# Deferred

Note, that entity spawns issued with [`Commands`](crate::system::Commands)
are visible only after deferred operations are applied, typically after the
system that queued them.

# Time complexity

`Spawned` is not [`ArchetypeFilter`], which practically means that if query matches million
entities, `Spawned` filter will iterate over all of them even if none of them were spawned.

For example, these two systems are roughly equivalent in terms of performance:

```
# use bevy_ecs::entity::Entity;
# use bevy_ecs::system::Query;
# use bevy_ecs::query::Spawned;
# use bevy_ecs::query::SpawnDetails;

fn system1(query: Query<Entity, Spawned>) {
    for entity in &query { /* entity spawned */ }
}

fn system2(query: Query<(Entity, SpawnDetails)>) {
    for (entity, spawned) in &query {
        if spawned.is_spawned() { /* entity spawned */ }
    }
}
```

# Examples

```
# use bevy_ecs::component::Component;
# use bevy_ecs::query::Spawned;
# use bevy_ecs::system::IntoSystem;
# use bevy_ecs::system::Query;
#
# #[derive(Component, Debug)]
# struct Name {};

fn print_spawning_entities(query: Query<&Name, Spawned>) {
    for name in &query {
        println!("Entity spawned: {:?}", name);
    }
}

# bevy_ecs::system::assert_is_system(print_spawning_entities);
```

**Unit Struct**

**Trait Implementations:**

- **QueryFilter**
  - `fn filter_fetch(_state: &<Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, _table_row: TableRow) -> bool`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, _state: &'s (), last_run: Tick, this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s (), _archetype: &'w Archetype, _table: &'w Table)`
  - `fn set_table<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s (), _table: &'w Table)`
  - `fn update_component_access(_state: &(), _access: & mut FilteredAccess)`
  - `fn init_nested_access(_state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(_world: & mut World)`
  - `fn get_state(_components: &Components) -> Option<()>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(_state: &(), _set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(_state: & mut <Self as >::State, _world: UnsafeWorldCell)`



## bevy_ecs::query::filter::With

*Struct*

Filter that selects entities with a component `T`.

This can be used in a [`Query`](crate::system::Query) if entities are required to have the
component `T` but you don't actually care about components value.

This is the negation of [`Without`].

# Examples

```
# use bevy_ecs::component::Component;
# use bevy_ecs::query::With;
# use bevy_ecs::system::IntoSystem;
# use bevy_ecs::system::Query;
#
# #[derive(Component)]
# struct IsBeautiful;
# #[derive(Component)]
# struct Name { name: &'static str };
#
fn compliment_entity_system(query: Query<&Name, With<IsBeautiful>>) {
    for name in &query {
        println!("{} is looking lovely today!", name.name);
    }
}
# bevy_ecs::system::assert_is_system(compliment_entity_system);
```

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Traits:** ArchetypeFilter

**Trait Implementations:**

- **QueryFilter**
  - `fn filter_fetch(_state: &<Self as >::State, _fetch: & mut <Self as >::Fetch, _entity: Entity, _table_row: TableRow) -> bool`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(_: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch(_world: UnsafeWorldCell, _state: &ComponentId, _last_run: Tick, _this_run: Tick)`
  - `fn set_archetype(_fetch: & mut (), _state: &ComponentId, _archetype: &Archetype, _table: &Table)`
  - `fn set_table(_fetch: & mut (), _state: &ComponentId, _table: &Table)`
  - `fn update_component_access(id: &ComponentId, access: & mut FilteredAccess)`
  - `fn init_nested_access(_state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> ComponentId`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(id: &ComponentId, set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(_state: & mut <Self as >::State, _world: UnsafeWorldCell)`



## bevy_ecs::query::filter::Without

*Struct*

Filter that selects entities without a component `T`.

This is the negation of [`With`].

# Examples

```
# use bevy_ecs::component::Component;
# use bevy_ecs::query::Without;
# use bevy_ecs::system::IntoSystem;
# use bevy_ecs::system::Query;
#
# #[derive(Component)]
# struct Permit;
# #[derive(Component)]
# struct Name { name: &'static str };
#
fn no_permit_system(query: Query<&Name, Without<Permit>>) {
    for name in &query{
        println!("{} has no permit!", name.name);
    }
}
# bevy_ecs::system::assert_is_system(no_permit_system);
```

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Traits:** ArchetypeFilter

**Trait Implementations:**

- **QueryFilter**
  - `fn filter_fetch(_state: &<Self as >::State, _fetch: & mut <Self as >::Fetch, _entity: Entity, _table_row: TableRow) -> bool`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(_: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch(_world: UnsafeWorldCell, _state: &ComponentId, _last_run: Tick, _this_run: Tick)`
  - `fn set_archetype(_fetch: & mut (), _state: &ComponentId, _archetype: &Archetype, _table: &Table)`
  - `fn set_table(_fetch: & mut (), _state: &<Self as >::State, _table: &Table)`
  - `fn update_component_access(id: &ComponentId, access: & mut FilteredAccess)`
  - `fn init_nested_access(_state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> ComponentId`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(id: &ComponentId, set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(_state: & mut <Self as >::State, _world: UnsafeWorldCell)`



