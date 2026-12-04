**bevy_asset > asset_changed**

# Module: asset_changed

## Contents

**Structs**

- [`AssetChanged`](#assetchanged) - Filter that selects entities with an `A` for an asset that changed

---

## bevy_asset::asset_changed::AssetChanged

*Struct*

Filter that selects entities with an `A` for an asset that changed
after the system last ran, where `A` is a component that implements
[`AsAssetId`].

Unlike `Changed<A>`, this is true whenever the asset for the `A`
in `ResMut<Assets<A>>` changed. For example, when a mesh changed through the
[`Assets<Mesh>::get_mut`] method, `AssetChanged<Mesh>` will iterate over all
entities with the `Handle<Mesh>` for that mesh. Meanwhile, `Changed<Handle<Mesh>>`
will iterate over no entities.

Swapping the actual `A` component is a common pattern. So you
should check for _both_ `AssetChanged<A>` and `Changed<A>` with
`Or<(Changed<A>, AssetChanged<A>)>`.

# Quirks

- Asset changes are registered in the [`AssetEventSystems`] system set.
- Removed assets are not detected.

The list of changed assets only gets updated in the [`AssetEventSystems`] system set,
which runs in `PostUpdate`. Therefore, `AssetChanged` will only pick up asset changes in schedules
following [`AssetEventSystems`] or the next frame. Consider adding the system in the `Last` schedule
after [`AssetEventSystems`] if you need to react without frame delay to asset changes.

# Performance

When at least one `A` is updated, this will
read a hashmap once per entity with an `A` component. The
runtime of the query is proportional to how many entities with an `A`
it matches.

If no `A` asset updated since the last time the system ran, then no lookups occur.

[`AssetEventSystems`]: crate::AssetEventSystems
[`Assets<Mesh>::get_mut`]: crate::Assets::get_mut

**Generic Parameters:**
- A

**Tuple Struct**: `()`

**Trait Implementations:**

- **QueryFilter**
  - `fn filter_fetch(state: &<Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, table_row: TableRow) -> bool`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, last_run: Tick, this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, archetype: &'w Archetype, table: &'w Table)`
  - `fn set_table<'w, 's>(fetch: & mut <Self as >::Fetch, state: &<Self as >::State, table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, system_name: Option<&str>, component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> AssetChangedState<A>`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(state: &<Self as >::State, set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(_state: & mut <Self as >::State, _world: UnsafeWorldCell)`



