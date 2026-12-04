**bevy_ecs > query > fetch**

# Module: query::fetch

## Contents

**Structs**

- [`AnyOf`](#anyof) - The `AnyOf` query parameter fetches entities with any of the component types included in T.
- [`Has`](#has) - Returns a bool that describes if an entity has the component `T`.
- [`NestedQuery`](#nestedquery) - A helper type for accessing a [`Query`] within a [`QueryData`].
- [`ReadFetch`](#readfetch) - The [`WorldQuery::Fetch`] type for `& T`.
- [`SpawnDetails`](#spawndetails) - The `SpawnDetails` query parameter fetches the [`Tick`] the entity was spawned at.
- [`WriteFetch`](#writefetch) - The [`WorldQuery::Fetch`] type for `&mut T`.

**Traits**

- [`ArchetypeQueryData`](#archetypequerydata) - A marker trait to indicate that the query data filters at an archetype level.
- [`ContiguousQueryData`](#contiguousquerydata) - A [`QueryData`] which allows getting a direct access to contiguous chunks of components'
- [`IterQueryData`](#iterquerydata) - A [`QueryData`] for which instances may be alive for different entities concurrently.
- [`QueryData`](#querydata) - Types that can be fetched from a [`World`] using a [`Query`].
- [`ReadOnlyQueryData`](#readonlyquerydata) - A [`QueryData`] that is read only.
- [`ReleaseStateQueryData`](#releasestatequerydata) - A [`QueryData`] that does not borrow from its [`QueryState`].
- [`SingleEntityQueryData`](#singleentityquerydata) - A [`QueryData`] that only accesses data from the current entity, the one passed to [`QueryData::fetch`].

**Type Aliases**

- [`QueryItem`](#queryitem) - The item type returned when a [`WorldQuery`] is iterated over
- [`ROQueryItem`](#roqueryitem) - The read-only variant of the item type returned when a [`QueryData`] is iterated over immutably

---

## bevy_ecs::query::fetch::AnyOf

*Struct*

The `AnyOf` query parameter fetches entities with any of the component types included in T.

`Query<AnyOf<(&A, &B, &mut C)>>` is equivalent to `Query<(Option<&A>, Option<&B>, Option<&mut C>), Or<(With<A>, With<B>, With<C>)>>`.
Each of the components in `T` is returned as an `Option`, as with `Option<A>` queries.
Entities are guaranteed to have at least one of the components in `T`.

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Traits:** ReadOnlyQueryData, ReadOnlyQueryData, ReadOnlyQueryData, ReadOnlyQueryData, ReadOnlyQueryData, ArchetypeQueryData, ArchetypeQueryData, IterQueryData, ArchetypeQueryData, IterQueryData, ArchetypeQueryData, IterQueryData, ArchetypeQueryData, IterQueryData, IterQueryData, SingleEntityQueryData, SingleEntityQueryData, SingleEntityQueryData, SingleEntityQueryData, SingleEntityQueryData, ReadOnlyQueryData, ReadOnlyQueryData, ReadOnlyQueryData, ReadOnlyQueryData, ReadOnlyQueryData, ReadOnlyQueryData, ArchetypeQueryData, ArchetypeQueryData, IterQueryData, ArchetypeQueryData, IterQueryData, ArchetypeQueryData, IterQueryData, ArchetypeQueryData, IterQueryData, ArchetypeQueryData, IterQueryData, SingleEntityQueryData, SingleEntityQueryData, SingleEntityQueryData, SingleEntityQueryData, SingleEntityQueryData, SingleEntityQueryData, ReadOnlyQueryData, ReadOnlyQueryData, ReadOnlyQueryData, ReadOnlyQueryData, ReadOnlyQueryData, ArchetypeQueryData, IterQueryData, ArchetypeQueryData, IterQueryData, ArchetypeQueryData, IterQueryData, ArchetypeQueryData, IterQueryData, ArchetypeQueryData, IterQueryData, IterQueryData, SingleEntityQueryData, SingleEntityQueryData, SingleEntityQueryData, SingleEntityQueryData, SingleEntityQueryData

**Trait Implementations:**

- **QueryData**
  - `fn shrink<'wlong, 'wshort, 's>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn fetch<'w, 's>(_state: &'s <Self as >::State, _fetch: & mut <Self as >::Fetch, _entity: Entity, _table_row: TableRow) -> Option<<Self as >::Item>`
  - `fn iter_access(state: &<Self as >::State) -> impl Trait`
- **QueryData**
  - `fn shrink<'wlong, 'wshort, 's>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn fetch<'w, 's>(_state: &'s <Self as >::State, _fetch: & mut <Self as >::Fetch, _entity: Entity, _table_row: TableRow) -> Option<<Self as >::Item>`
  - `fn iter_access(state: &<Self as >::State) -> impl Trait`
- **QueryData**
  - `fn shrink<'wlong, 'wshort, 's>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn fetch<'w, 's>(_state: &'s <Self as >::State, _fetch: & mut <Self as >::Fetch, _entity: Entity, _table_row: TableRow) -> Option<<Self as >::Item>`
  - `fn iter_access(state: &<Self as >::State) -> impl Trait`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(_world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, _last_run: Tick, _this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _archetype: &'w Archetype, _table: &'w Table)`
  - `fn set_table<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, system_name: Option<&str>, component_access_set: & mut FilteredAccessSet, world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(_state: &<Self as >::State, _set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, world: UnsafeWorldCell)`
- **ContiguousQueryData**
  - `fn fetch_contiguous<'w, 's>(state: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, entities: &'w [Entity], range: Range<u32>) -> <Self as >::Contiguous`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(_world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, _last_run: Tick, _this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _archetype: &'w Archetype, _table: &'w Table)`
  - `fn set_table<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, system_name: Option<&str>, component_access_set: & mut FilteredAccessSet, world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(_state: &<Self as >::State, _set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, world: UnsafeWorldCell)`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(_world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, _last_run: Tick, _this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _archetype: &'w Archetype, _table: &'w Table)`
  - `fn set_table<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, system_name: Option<&str>, component_access_set: & mut FilteredAccessSet, world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(_state: &<Self as >::State, _set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, world: UnsafeWorldCell)`
- **ContiguousQueryData**
  - `fn fetch_contiguous<'w, 's>(state: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, entities: &'w [Entity], range: Range<u32>) -> <Self as >::Contiguous`
- **ContiguousQueryData**
  - `fn fetch_contiguous<'w, 's>(state: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, entities: &'w [Entity], range: Range<u32>) -> <Self as >::Contiguous`
- **ContiguousQueryData**
  - `fn fetch_contiguous<'w, 's>(state: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, entities: &'w [Entity], range: Range<u32>) -> <Self as >::Contiguous`
- **ContiguousQueryData**
  - `fn fetch_contiguous<'w, 's>(state: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, entities: &'w [Entity], range: Range<u32>) -> <Self as >::Contiguous`
- **ContiguousQueryData**
  - `fn fetch_contiguous<'w, 's>(state: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, entities: &'w [Entity], range: Range<u32>) -> <Self as >::Contiguous`
- **ReleaseStateQueryData**
  - `fn release_state<'w>((i0, i1): <Self as >::Item) -> <Self as >::Item`
- **QueryData**
  - `fn shrink<'wlong, 'wshort, 's>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn fetch<'w, 's>(_state: &'s <Self as >::State, _fetch: & mut <Self as >::Fetch, _entity: Entity, _table_row: TableRow) -> Option<<Self as >::Item>`
  - `fn iter_access(state: &<Self as >::State) -> impl Trait`
- **ContiguousQueryData**
  - `fn fetch_contiguous<'w, 's>(state: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, entities: &'w [Entity], range: Range<u32>) -> <Self as >::Contiguous`
- **ContiguousQueryData**
  - `fn fetch_contiguous<'w, 's>(state: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, entities: &'w [Entity], range: Range<u32>) -> <Self as >::Contiguous`
- **ReleaseStateQueryData**
  - `fn release_state<'w>((i0, i1, i2, i3, i4): <Self as >::Item) -> <Self as >::Item`
- **ContiguousQueryData**
  - `fn fetch_contiguous<'w, 's>(state: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, entities: &'w [Entity], range: Range<u32>) -> <Self as >::Contiguous`
- **QueryData**
  - `fn shrink<'wlong, 'wshort, 's>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn fetch<'w, 's>(_state: &'s <Self as >::State, _fetch: & mut <Self as >::Fetch, _entity: Entity, _table_row: TableRow) -> Option<<Self as >::Item>`
  - `fn iter_access(state: &<Self as >::State) -> impl Trait`
- **ContiguousQueryData**
  - `fn fetch_contiguous<'w, 's>(state: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, entities: &'w [Entity], range: Range<u32>) -> <Self as >::Contiguous`
- **ReleaseStateQueryData**
  - `fn release_state<'w>((i0, i1, i2, i3, i4, i5, i6, i7): <Self as >::Item) -> <Self as >::Item`
- **ContiguousQueryData**
  - `fn fetch_contiguous<'w, 's>(state: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, entities: &'w [Entity], range: Range<u32>) -> <Self as >::Contiguous`
- **ContiguousQueryData**
  - `fn fetch_contiguous<'w, 's>(state: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, entities: &'w [Entity], range: Range<u32>) -> <Self as >::Contiguous`
- **ReleaseStateQueryData**
  - `fn release_state<'w>((i0, i1, i2, i3, i4, i5, i6, i7, i8, i9, i10): <Self as >::Item) -> <Self as >::Item`
- **ContiguousQueryData**
  - `fn fetch_contiguous<'w, 's>(state: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, entities: &'w [Entity], range: Range<u32>) -> <Self as >::Contiguous`
- **ContiguousQueryData**
  - `fn fetch_contiguous<'w, 's>(state: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, entities: &'w [Entity], range: Range<u32>) -> <Self as >::Contiguous`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(_world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, _last_run: Tick, _this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _archetype: &'w Archetype, _table: &'w Table)`
  - `fn set_table<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, system_name: Option<&str>, component_access_set: & mut FilteredAccessSet, world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(_state: &<Self as >::State, _set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, world: UnsafeWorldCell)`
- **ReleaseStateQueryData**
  - `fn release_state<'w>((i0, i1, i2, i3, i4, i5, i6, i7, i8, i9, i10, i11, i12, i13): <Self as >::Item) -> <Self as >::Item`
- **QueryData**
  - `fn shrink<'wlong, 'wshort, 's>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn fetch<'w, 's>(_state: &'s <Self as >::State, _fetch: & mut <Self as >::Fetch, _entity: Entity, _table_row: TableRow) -> Option<<Self as >::Item>`
  - `fn iter_access(state: &<Self as >::State) -> impl Trait`
- **ContiguousQueryData**
  - `fn fetch_contiguous<'w, 's>(state: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, entities: &'w [Entity], range: Range<u32>) -> <Self as >::Contiguous`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(_world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, _last_run: Tick, _this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _archetype: &'w Archetype, _table: &'w Table)`
  - `fn set_table<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, system_name: Option<&str>, component_access_set: & mut FilteredAccessSet, world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(_state: &<Self as >::State, _set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, world: UnsafeWorldCell)`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(_world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, _last_run: Tick, _this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _archetype: &'w Archetype, _table: &'w Table)`
  - `fn set_table<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, system_name: Option<&str>, component_access_set: & mut FilteredAccessSet, world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(_state: &<Self as >::State, _set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, world: UnsafeWorldCell)`
- **ContiguousQueryData**
  - `fn fetch_contiguous<'w, 's>(state: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, entities: &'w [Entity], range: Range<u32>) -> <Self as >::Contiguous`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(_world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, _last_run: Tick, _this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _archetype: &'w Archetype, _table: &'w Table)`
  - `fn set_table<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, system_name: Option<&str>, component_access_set: & mut FilteredAccessSet, world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(_state: &<Self as >::State, _set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, world: UnsafeWorldCell)`
- **QueryData**
  - `fn shrink<'wlong, 'wshort, 's>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn fetch<'w, 's>(_state: &'s <Self as >::State, _fetch: & mut <Self as >::Fetch, _entity: Entity, _table_row: TableRow) -> Option<<Self as >::Item>`
  - `fn iter_access(state: &<Self as >::State) -> impl Trait`
- **QueryData**
  - `fn shrink<'wlong, 'wshort, 's>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn fetch<'w, 's>(_state: &'s <Self as >::State, _fetch: & mut <Self as >::Fetch, _entity: Entity, _table_row: TableRow) -> Option<<Self as >::Item>`
  - `fn iter_access(state: &<Self as >::State) -> impl Trait`
- **QueryData**
  - `fn shrink<'wlong, 'wshort, 's>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn fetch<'w, 's>(_state: &'s <Self as >::State, _fetch: & mut <Self as >::Fetch, _entity: Entity, _table_row: TableRow) -> Option<<Self as >::Item>`
  - `fn iter_access(state: &<Self as >::State) -> impl Trait`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(_world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, _last_run: Tick, _this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _archetype: &'w Archetype, _table: &'w Table)`
  - `fn set_table<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, system_name: Option<&str>, component_access_set: & mut FilteredAccessSet, world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(_state: &<Self as >::State, _set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, world: UnsafeWorldCell)`
- **ReleaseStateQueryData**
  - `fn release_state<'w>((): <Self as >::Item) -> <Self as >::Item`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(_world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, _last_run: Tick, _this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _archetype: &'w Archetype, _table: &'w Table)`
  - `fn set_table<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, system_name: Option<&str>, component_access_set: & mut FilteredAccessSet, world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(_state: &<Self as >::State, _set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, world: UnsafeWorldCell)`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(_world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, _last_run: Tick, _this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _archetype: &'w Archetype, _table: &'w Table)`
  - `fn set_table<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, system_name: Option<&str>, component_access_set: & mut FilteredAccessSet, world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(_state: &<Self as >::State, _set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, world: UnsafeWorldCell)`
- **ReleaseStateQueryData**
  - `fn release_state<'w>((i0, i1, i2): <Self as >::Item) -> <Self as >::Item`
- **ReleaseStateQueryData**
  - `fn release_state<'w>((i0, i1, i2, i3, i4, i5): <Self as >::Item) -> <Self as >::Item`
- **QueryData**
  - `fn shrink<'wlong, 'wshort, 's>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn fetch<'w, 's>(_state: &'s <Self as >::State, _fetch: & mut <Self as >::Fetch, _entity: Entity, _table_row: TableRow) -> Option<<Self as >::Item>`
  - `fn iter_access(state: &<Self as >::State) -> impl Trait`
- **ReleaseStateQueryData**
  - `fn release_state<'w>((i0, i1, i2, i3, i4, i5, i6, i7, i8): <Self as >::Item) -> <Self as >::Item`
- **QueryData**
  - `fn shrink<'wlong, 'wshort, 's>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn fetch<'w, 's>(_state: &'s <Self as >::State, _fetch: & mut <Self as >::Fetch, _entity: Entity, _table_row: TableRow) -> Option<<Self as >::Item>`
  - `fn iter_access(state: &<Self as >::State) -> impl Trait`
- **ReleaseStateQueryData**
  - `fn release_state<'w>((i0, i1, i2, i3, i4, i5, i6, i7, i8, i9, i10, i11): <Self as >::Item) -> <Self as >::Item`
- **ReleaseStateQueryData**
  - `fn release_state<'w>((i0, i1, i2, i3, i4, i5, i6, i7, i8, i9, i10, i11, i12, i13, i14): <Self as >::Item) -> <Self as >::Item`
- **QueryData**
  - `fn shrink<'wlong, 'wshort, 's>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn fetch<'w, 's>(_state: &'s <Self as >::State, _fetch: & mut <Self as >::Fetch, _entity: Entity, _table_row: TableRow) -> Option<<Self as >::Item>`
  - `fn iter_access(state: &<Self as >::State) -> impl Trait`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(_world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, _last_run: Tick, _this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _archetype: &'w Archetype, _table: &'w Table)`
  - `fn set_table<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, system_name: Option<&str>, component_access_set: & mut FilteredAccessSet, world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(_state: &<Self as >::State, _set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, world: UnsafeWorldCell)`
- **QueryData**
  - `fn shrink<'wlong, 'wshort, 's>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn fetch<'w, 's>(_state: &'s <Self as >::State, _fetch: & mut <Self as >::Fetch, _entity: Entity, _table_row: TableRow) -> Option<<Self as >::Item>`
  - `fn iter_access(state: &<Self as >::State) -> impl Trait`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(_world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, _last_run: Tick, _this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _archetype: &'w Archetype, _table: &'w Table)`
  - `fn set_table<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, system_name: Option<&str>, component_access_set: & mut FilteredAccessSet, world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(_state: &<Self as >::State, _set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, world: UnsafeWorldCell)`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(_world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, _last_run: Tick, _this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _archetype: &'w Archetype, _table: &'w Table)`
  - `fn set_table<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, system_name: Option<&str>, component_access_set: & mut FilteredAccessSet, world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(_state: &<Self as >::State, _set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, world: UnsafeWorldCell)`
- **QueryData**
  - `fn shrink<'wlong, 'wshort, 's>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn fetch<'w, 's>(_state: &'s <Self as >::State, _fetch: & mut <Self as >::Fetch, _entity: Entity, _table_row: TableRow) -> Option<<Self as >::Item>`
  - `fn iter_access(state: &<Self as >::State) -> impl Trait`
- **QueryData**
  - `fn shrink<'wlong, 'wshort, 's>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn fetch<'w, 's>(_state: &'s <Self as >::State, _fetch: & mut <Self as >::Fetch, _entity: Entity, _table_row: TableRow) -> Option<<Self as >::Item>`
  - `fn iter_access(state: &<Self as >::State) -> impl Trait`
- **ReleaseStateQueryData**
  - `fn release_state<'w>((i): <Self as >::Item) -> <Self as >::Item`
- **ReleaseStateQueryData**
  - `fn release_state<'w>((i0, i1, i2, i3): <Self as >::Item) -> <Self as >::Item`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(_world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, _last_run: Tick, _this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _archetype: &'w Archetype, _table: &'w Table)`
  - `fn set_table<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, system_name: Option<&str>, component_access_set: & mut FilteredAccessSet, world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(_state: &<Self as >::State, _set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, world: UnsafeWorldCell)`
- **ReleaseStateQueryData**
  - `fn release_state<'w>((i0, i1, i2, i3, i4, i5, i6): <Self as >::Item) -> <Self as >::Item`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(_world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, _last_run: Tick, _this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _archetype: &'w Archetype, _table: &'w Table)`
  - `fn set_table<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, system_name: Option<&str>, component_access_set: & mut FilteredAccessSet, world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(_state: &<Self as >::State, _set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, world: UnsafeWorldCell)`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(_world: UnsafeWorldCell<'w>, state: &'s <Self as >::State, _last_run: Tick, _this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _archetype: &'w Archetype, _table: &'w Table)`
  - `fn set_table<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _table: &'w Table)`
  - `fn update_component_access(state: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, system_name: Option<&str>, component_access_set: & mut FilteredAccessSet, world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(_state: &<Self as >::State, _set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, world: UnsafeWorldCell)`
- **ReleaseStateQueryData**
  - `fn release_state<'w>((i0, i1, i2, i3, i4, i5, i6, i7, i8, i9): <Self as >::Item) -> <Self as >::Item`
- **QueryData**
  - `fn shrink<'wlong, 'wshort, 's>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn fetch<'w, 's>(_state: &'s <Self as >::State, _fetch: & mut <Self as >::Fetch, _entity: Entity, _table_row: TableRow) -> Option<<Self as >::Item>`
  - `fn iter_access(state: &<Self as >::State) -> impl Trait`
- **ReleaseStateQueryData**
  - `fn release_state<'w>((i0, i1, i2, i3, i4, i5, i6, i7, i8, i9, i10, i11, i12): <Self as >::Item) -> <Self as >::Item`



## bevy_ecs::query::fetch::ArchetypeQueryData

*Trait*

A marker trait to indicate that the query data filters at an archetype level.

This is needed to implement [`ExactSizeIterator`] for
[`QueryIter`](crate::query::QueryIter) that contains archetype-level filters.

The trait must only be implemented for query data where its corresponding [`QueryData::IS_ARCHETYPAL`] is [`prim@true`].



## bevy_ecs::query::fetch::ContiguousQueryData

*Trait*

A [`QueryData`] which allows getting a direct access to contiguous chunks of components'
values, which may be used to apply simd-operations.

Contiguous iteration may be done via:
- [`Query::contiguous_iter`](crate::system::Query::contiguous_iter),
- [`Query::contiguous_iter_mut`](crate::system::Query::contiguous_iter_mut),


**Methods:**

- `Contiguous`: Item returned by [`ContiguousQueryData::fetch_contiguous`].
- `fetch_contiguous`: Fetch [`ContiguousQueryData::Contiguous`] which represents a contiguous chunk of memory (e.g., an array) in the current [`Table`].



## bevy_ecs::query::fetch::Has

*Struct*

Returns a bool that describes if an entity has the component `T`.

This can be used in a [`Query`] if you want to know whether or not entities
have the component `T`  but don't actually care about the component's value.

# Footguns

Note that a `Query<Has<T>>` will match all existing entities.
Beware! Even if it matches all entities, it doesn't mean that `query.get(entity)`
will always return `Ok(bool)`.

In the case of a non-existent entity, such as a despawned one, it will return `Err`.
A workaround is to replace `query.get(entity).unwrap()` by
`query.get(entity).unwrap_or_default()`.

# Examples

```
# use bevy_ecs::component::Component;
# use bevy_ecs::query::Has;
# use bevy_ecs::system::IntoSystem;
# use bevy_ecs::system::Query;
#
# #[derive(Component)]
# struct IsHungry;
# #[derive(Component)]
# struct Name { name: &'static str };
#
fn food_entity_system(query: Query<(&Name, Has<IsHungry>) >) {
    for (name, is_hungry) in &query {
        if is_hungry{
            println!("{} would like some food.", name.name);
        } else {
            println!("{} has had sufficient.", name.name);
        }
    }
}
# bevy_ecs::system::assert_is_system(food_entity_system);
```

```
# use bevy_ecs::component::Component;
# use bevy_ecs::query::Has;
# use bevy_ecs::system::IntoSystem;
# use bevy_ecs::system::Query;
#
# #[derive(Component)]
# struct Alpha{has_beta: bool};
# #[derive(Component)]
# struct Beta { has_alpha: bool };
#
// Unlike `Option<&T>`, `Has<T>` is compatible with `&mut T`
// as it does not actually access any data.
fn alphabet_entity_system(mut alphas: Query<(&mut Alpha, Has<Beta>)>, mut betas: Query<(&mut Beta, Has<Alpha>)>) {
    for (mut alpha, has_beta) in alphas.iter_mut() {
        alpha.has_beta = has_beta;
    }
    for (mut beta, has_alpha) in betas.iter_mut() {
        beta.has_alpha = has_alpha;
    }
}
# bevy_ecs::system::assert_is_system(alphabet_entity_system);
```

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Traits:** ArchetypeQueryData, SingleEntityQueryData, IterQueryData, ReadOnlyQueryData

**Trait Implementations:**

- **QueryData**
  - `fn shrink<'wlong, 'wshort, 's>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn fetch<'w, 's>(_state: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, _entity: Entity, _table_row: TableRow) -> Option<<Self as >::Item>`
  - `fn iter_access(_state: &<Self as >::State) -> impl Trait`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> Result<(), core::fmt::Error>`
- **ReleaseStateQueryData**
  - `fn release_state<'w>(item: <Self as >::Item) -> <Self as >::Item`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(_world: UnsafeWorldCell<'w>, _state: &'s <Self as >::State, _last_run: Tick, _this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, archetype: &'w Archetype, _table: &Table)`
  - `fn set_table<'w, 's>(fetch: & mut <Self as >::Fetch, state: &'s <Self as >::State, table: &'w Table)`
  - `fn update_component_access(component_id: &<Self as >::State, access: & mut FilteredAccess)`
  - `fn init_nested_access(_state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> ComponentId`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(_state: &<Self as >::State, _set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(_state: & mut <Self as >::State, _world: UnsafeWorldCell)`
- **ContiguousQueryData**
  - `fn fetch_contiguous<'w, 's>(_state: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, _entities: &'w [Entity], _range: Range<u32>) -> <Self as >::Contiguous`



## bevy_ecs::query::fetch::IterQueryData

*Trait*

A [`QueryData`] for which instances may be alive for different entities concurrently.

Rust [`Iterator`]s don't connect the lifetime in [`Iterator::next`] to anything in [`Iterator::Item`],
so later calls don't invalidate earlier items.
This is how methods like [`Iterator::collect`] work.
It is therefore unsound to offer an [`Iterator`] for a [`QueryData`] for which only one instance may be alive concurrently.

To iterate over a [`QueryData`] that does not implement [`IterQueryData`],
use the [`QueryIter::fetch_next()`](crate::query::QueryIter::fetch_next) method.

For `QueryData` that implement this trait, [`QueryData::fetch`] may be called for one entity while an item is still alive for a different entity.

All [`SingleEntityQueryData`] types are [`IterQueryData`].
They only access data on the current entity, the one passed to [`QueryData::fetch`],
so the access for different entities will always be disjoint.

All [`ReadOnlyQueryData`] types are [`IterQueryData`].
Even if they access data on entities other than the current one,
that access is read-only and it's sound for it to alias.

Queries with a nested query that performs mutable access should generally *not* be [`IterQueryData`],
although they can be if they have a way to prove that all accesses through the nested query are disjoint.

# Safety

This [`QueryData`] must not perform conflicting access when fetched for different entities.



## bevy_ecs::query::fetch::NestedQuery

*Struct*

A helper type for accessing a [`Query`] within a [`QueryData`].

This is intended to be used inside other implementations of [`QueryData`],
either for manual implementations or `#[derive(QueryData)]`.
It is not normally useful to query directly,
since it's equivalent to adding another [`Query`] parameter to a system.

Note that this requires the inner query to be a [`ReadOnlyQueryData`]
to prevent mutable aliasing.

```
# use bevy_ecs::prelude::*;
# use bevy_ecs::query::NestedQuery;
#
# #[derive(Component)]
# struct A;
fn system(mut query: Query<NestedQuery<&A>>) {
    // This works, because it performs read-only iteration
    for a in &query {
        let a: Query<&A> = a;
    }
}
```

```compile_fail
# use bevy_ecs::prelude::*;
# use bevy_ecs::query::NestedQuery;
#
# #[derive(Component)]
# struct A;
fn system(mut query: Query<NestedQuery<&mut A>>) {
    // This fails, because it would allow mutable aliasing of `&mut A`
    for a in &mut query {
        let a: Query<&mut A> = a;
    }
}
```

# Example

The simplest way to use a `NestedQuery` is with a `#[derive(QueryData)]` struct.
The `Query` will be available on the generated `Item` struct,
and we can use the query in methods on that struct.

```
# use bevy_ecs::prelude::*;
# use bevy_ecs::query::{NestedQuery, QueryData, QueryFilter, ReadOnlyQueryData};
#
# #[derive(Component)]
# struct Data(usize);
#
# let mut world = World::new();
#
// We want to create a relational query data
// that lets us query components on an entity's parent,
// like this:
let root = world.spawn(Data(3)).id();
let child = world.spawn(ChildOf(root)).id();

let mut query = world.query::<Parent<&Data>>();
let &Data(data) = query.query(&mut world).get(child).unwrap().data().unwrap();
assert_eq!(data, 3);

// We derive a query data struct that contains the relation plus a `NestedQuery`
#[derive(QueryData)]
struct Parent<D: ReadOnlyQueryData + 'static, F: QueryFilter + 'static = ()> {
    // This will query `ChildOf` on the entity itself,
    // so we can find the parent entity
    parent: &'static ChildOf,
    // This will provide a `Query` that we can use to
    // query data on the parent entity
    nested_query: NestedQuery<D, F>,
}

// And add a method on the generated item struct to invoke the nested query.
impl<'w, 's, D: ReadOnlyQueryData + 'static, F: QueryFilter + 'static> ParentItem<'w, 's, D, F> {
    fn data(&self) -> Option<D::Item<'w, 's>> {
        // We need to use `_inner` methods to return the full `'w` lifetime.
        self.nested_query.get_inner(self.parent.parent()).ok()
    }
}
```

In order to make a query that returns the inner query data directly,
instead of through an intermediate `Item` struct,
you can implement `QueryData` manually by delegating to `NestedQuery`.

```
# use bevy_ecs::{
#     archetype::Archetype,
#     change_detection::Tick,
#     component::{ComponentId, Components},
#     prelude::*,
#     query::{
#         EcsAccessType, FilteredAccess, FilteredAccessSet, IterQueryData, NestedQuery,
#         QueryData, QueryFilter, ReadOnlyQueryData, ReleaseStateQueryData, WorldQuery,
#     },
#     storage::{Table, TableRow},
#     world::unsafe_world_cell::UnsafeWorldCell,
# };
#
# #[derive(Component)]
# struct Data(usize);
#
# let mut world = World::new();
#
// We want to create a relational query data
// that lets us query components on an entity's parent,
// like this:
let root = world.spawn(Data(3)).id();
let child = world.spawn(ChildOf(root)).id();

let mut query = world.query::<Parent<&Data>>();
let &Data(data) = query.query(&mut world).get(child).unwrap();
assert_eq!(data, 3);

// This is the relational query data.
// This will never actually be constructed,
// and is only used as a `QueryData` type.
pub struct Parent<D: ReadOnlyQueryData, F: QueryFilter = ()>(D, F);

// A type alias to delegate the `QueryData` impls to.
// We need to refer to this type a lot, so the alias will help.
// This could also be a `#[derive(QueryData)]` type.
type ParentInner<D, F> = (
    // This will query `ChildOf` on the entity itself,
    // so we can find the parent entity
    &'static ChildOf,
    // This will provide a `Query` that we can use to
    // query data on the parent entity
    NestedQuery<D, F>,
);

unsafe impl<D: ReadOnlyQueryData + 'static, F: QueryFilter + 'static> QueryData for Parent<D, F> {
    // Set `Item` to what we need for this relational query.
    // Here we use the output of `D`.
    type Item<'w, 's> = D::Item<'w, 's>;

    unsafe fn fetch<'w, 's>(state: &'s Self::State, fetch: &mut Self::Fetch<'w>, entity: Entity, table_row: TableRow) -> Option<Self::Item<'w, 's>> {
        // In `fetch`, first delegate to the type alias to get the parts:
        let (&ChildOf(parent), nested_query) =
            <ParentInner<D, F> as QueryData>::fetch(state, fetch, entity, table_row)?;
        // Then use the `NestedQuery` to get the data we need.
        // We need to use `_inner` methods to return the full `'w` lifetime.
        nested_query.get_inner(parent).ok()
    }

    fn shrink<'wlong: 'wshort, 'wshort, 's>(item: Self::Item<'wlong, 's>) -> Self::Item<'wshort, 's> {
        D::shrink(item)
    }

    // Set `ReadOnly` to `Self`,
    // as `NestedQuery` does not yet support mutable queries.
    type ReadOnly = Self;

    // Delegate everything else on `QueryData` and `WorldQuery` to the type alias.
    // This is sound for `unsafe` items because they delegate to the
    // sound implementations on the type alias.
    const IS_READ_ONLY: bool = <ParentInner<D, F> as QueryData>::IS_READ_ONLY;
    const IS_ARCHETYPAL: bool = <ParentInner<D, F> as QueryData>::IS_ARCHETYPAL;

    fn iter_access(state: &Self::State) -> impl Iterator<Item = EcsAccessType<'_>> {
        <ParentInner<D, F> as QueryData>::iter_access(state)
    }
}

unsafe impl<D: ReadOnlyQueryData + 'static, F: QueryFilter + 'static> WorldQuery for Parent<D, F> {
    type Fetch<'w> = <ParentInner<D, F> as WorldQuery>::Fetch<'w>;
    type State = <ParentInner<D, F> as WorldQuery>::State;

    fn shrink_fetch<'wlong: 'wshort, 'wshort>(fetch: Self::Fetch<'wlong>) -> Self::Fetch<'wshort> {
        <ParentInner<D, F> as WorldQuery>::shrink_fetch(fetch)
    }

    unsafe fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, state: &'s Self::State, last_run: Tick, this_run: Tick) -> Self::Fetch<'w> {
        <ParentInner<D, F> as WorldQuery>::init_fetch(world, state, last_run, this_run)
    }

    const IS_DENSE: bool = <ParentInner<D, F> as WorldQuery>::IS_DENSE;

    unsafe fn set_archetype<'w, 's>(fetch: &mut Self::Fetch<'w>, state: &'s Self::State, archetype: &'w Archetype, table: &'w Table) {
        <ParentInner<D, F> as WorldQuery>::set_archetype(fetch, state, archetype, table)
    }

    unsafe fn set_table<'w, 's>(fetch: &mut Self::Fetch<'w>, state: &'s Self::State, table: &'w Table) {
        <ParentInner<D, F> as WorldQuery>::set_table(fetch, state, table)
    }

    fn update_component_access(state: &Self::State, access: &mut FilteredAccess) {
        <ParentInner<D, F> as WorldQuery>::update_component_access(state, access)
    }

    fn init_nested_access(state: &Self::State, system_name: Option<&str>, component_access_set: &mut FilteredAccessSet, world: UnsafeWorldCell) {
        <ParentInner<D, F> as WorldQuery>::init_nested_access(state, system_name, component_access_set, world)
    }

    fn init_state(world: &mut World) -> Self::State {
        <ParentInner<D, F> as WorldQuery>::init_state(world)
    }

    fn get_state(components: &Components) -> Option<Self::State> {
        <ParentInner<D, F> as WorldQuery>::get_state(components)
    }

    fn matches_component_set(state: &Self::State, set_contains_id: &impl Fn(ComponentId) -> bool) -> bool {
        <ParentInner<D, F> as WorldQuery>::matches_component_set(state, set_contains_id)
    }

    fn update_archetypes(state: &mut Self::State, world: UnsafeWorldCell) {
        <ParentInner<D, F> as WorldQuery>::update_archetypes(state, world)
    }
}

// Also impl `ReadOnlyQueryData`, `IterQueryData`, and `ReleaseStateQueryData`
// These are safe because they delegate to the type alias, which is also read-only.
// Do *not* impl `ArchetypeQueryData`, because `fetch` sometimes returns `None`,
// and do *not* impl `SingleEntityQueryData`, because `NestedQuery` accesses other entities.
unsafe impl<D: ReadOnlyQueryData + 'static, F: QueryFilter + 'static> ReadOnlyQueryData for Parent<D, F> {}

unsafe impl<D: ReadOnlyQueryData + 'static, F: QueryFilter + 'static> IterQueryData for Parent<D, F> {}

impl<D: ReadOnlyQueryData + ReleaseStateQueryData + 'static, F: QueryFilter + 'static>
    ReleaseStateQueryData for Parent<D, F>
{
    fn release_state<'w>(item: Self::Item<'w, '_>) -> Self::Item<'w, 'static> {
        D::release_state(item)
    }
}
```

**Generic Parameters:**
- D
- F

**Tuple Struct**: `()`

**Traits:** IterQueryData, ReadOnlyQueryData, ArchetypeQueryData

**Trait Implementations:**

- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, _state: &'s <Self as >::State, last_run: Tick, this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w>(_fetch: & mut <Self as >::Fetch, _state: &<Self as >::State, _archetype: &'w Archetype, _table: &'w Table)`
  - `fn set_table<'w>(_fetch: & mut <Self as >::Fetch, _state: &<Self as >::State, _table: &'w Table)`
  - `fn update_component_access(_state: &<Self as >::State, _access: & mut FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, system_name: Option<&str>, component_access_set: & mut FilteredAccessSet, world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn get_state(_components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(_state: &<Self as >::State, _set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(state: & mut <Self as >::State, world: UnsafeWorldCell)`
- **QueryData**
  - `fn shrink<'wlong, 'wshort, 's>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn fetch<'w, 's>(state: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, _entity: Entity, _table_row: TableRow) -> Option<<Self as >::Item>`
  - `fn iter_access(_state: &<Self as >::State) -> impl Trait`



## bevy_ecs::query::fetch::QueryData

*Trait*

Types that can be fetched from a [`World`] using a [`Query`].

There are many types that natively implement this trait:

- **Component references. (&T and &mut T)**
  Fetches a component by reference (immutably or mutably).
- **`QueryData` tuples.**
  If every element of a tuple implements `QueryData`, then the tuple itself also implements the same trait.
  This enables a single `Query` to access multiple components.
  Due to the current lack of variadic generics in Rust, the trait has been implemented for tuples from 0 to 15 elements,
  but nesting of tuples allows infinite `WorldQuery`s.
- **[`Entity`].**
  Gets the identifier of the queried entity.
- **[`EntityLocation`].**
  Gets the location metadata of the queried entity.
- **[`SpawnDetails`].**
  Gets the tick the entity was spawned at.
- **[`EntityRef`].**
  Read-only access to arbitrary components on the queried entity.
- **[`EntityMut`].**
  Mutable access to arbitrary components on the queried entity.
- **[`&Archetype`](Archetype).**
  Read-only access to the archetype-level metadata of the queried entity.
- **[`Option`].**
  By default, a world query only tests entities that have the matching component types.
  Wrapping it into an `Option` will increase the query search space, and it will return `None` if an entity doesn't satisfy the `WorldQuery`.
- **[`AnyOf`].**
  Equivalent to wrapping each world query inside it into an `Option`.
- **[`Ref`].**
  Similar to change detection filters but it is used as a query fetch parameter.
  It exposes methods to check for changes to the wrapped component.
- **[`Mut`].**
  Mutable component access, with change detection data.
- **[`Has`].**
  Returns a bool indicating whether the entity has the specified component.

Implementing the trait manually can allow for a fundamentally new type of behavior.

# Trait derivation

Query design can be easily structured by deriving `QueryData` for custom types.
Despite the added complexity, this approach has several advantages over using `QueryData` tuples.
The most relevant improvements are:

- Reusability across multiple systems.
- There is no need to destructure a tuple since all fields are named.
- Subqueries can be composed together to create a more complex query.
- Methods can be implemented for the query items.
- There is no hardcoded limit on the number of elements.

This trait can only be derived for structs, if each field also implements `QueryData`.

```
# use bevy_ecs::prelude::*;
use bevy_ecs::query::QueryData;
#
# #[derive(Component)]
# struct ComponentA;
# #[derive(Component)]
# struct ComponentB;

#[derive(QueryData)]
struct MyQuery {
    entity: Entity,
    // It is required that all reference lifetimes are explicitly annotated, just like in any
    // struct. Each lifetime should be 'static.
    component_a: &'static ComponentA,
    component_b: &'static ComponentB,
}

fn my_system(query: Query<MyQuery>) {
    for q in &query {
        q.component_a;
    }
}
# bevy_ecs::system::assert_is_system(my_system);
```

## Macro expansion

Expanding the macro will declare one to five additional structs, depending on whether or not the struct is marked as mutable or as contiguous.
For a struct named `X`, the additional structs will be:

|Struct name|`mutable` only|`contiguous` target|Description|
|:---:|:---:|:---:|---|
|`XItem`|---|---|The type of the query item for `X`|
|`XReadOnlyItem`|✓|---|The type of the query item for `XReadOnly`|
|`XReadOnly`|✓|---|[`ReadOnly`] variant of `X`|
|`XContiguousItem`|---|`mutable` or `all`|The type of the contiguous query item for `X`|
|`XReadOnlyContiguousItem`|✓|`immutable` or `all`|The type of the contiguous query item for `XReadOnly`|

## Adding mutable references

Simply adding mutable references to a derived `QueryData` will result in a compilation error:

```compile_fail
# use bevy_ecs::prelude::*;
# use bevy_ecs::query::QueryData;
#
# #[derive(Component)]
# struct ComponentA;
#
#[derive(QueryData)]
struct CustomQuery {
    component_a: &'static mut ComponentA,
}
```

To grant mutable access to components, the struct must be marked with the `#[query_data(mutable)]` attribute.
This will also create three more structs that will be used for accessing the query immutably (see table above).

```
# use bevy_ecs::prelude::*;
# use bevy_ecs::query::QueryData;
#
# #[derive(Component)]
# struct ComponentA;
#
#[derive(QueryData)]
#[query_data(mutable)]
struct CustomQuery {
    component_a: &'static mut ComponentA,
}
```

## Supporting contiguous iteration

To create contiguous items additionally (to support contiguous iteration), the struct must be marked with the `#[query_data(contiguous(target))]` attribute,
where the target may be `all`, `mutable` or `immutable` (see the table above).

For mutable queries it may be done like this:
```
# use bevy_ecs::prelude::*;
# use bevy_ecs::query::QueryData;
#
# #[derive(Component)]
# struct ComponentA;
#
#[derive(QueryData)]
/// - contiguous(all) will create contiguous items for both read and mutable versions
/// - contiguous(mutable) will only create a contiguous item for the mutable version
/// - contiguous(immutable) will only create a contiguous item for the read only version
#[query_data(mutable, contiguous(all))]
struct CustomQuery {
    component_a: &'static mut ComponentA,
}
```

For immutable queries `contiguous(immutable)` attribute will be **ignored**, meanwhile `contiguous(mutable)` and `contiguous(all)`
will only generate a contiguous item for the (original) read only version.

To understand contiguous iteration refer to
[`Query::contiguous_iter`](`crate::system::Query::contiguous_iter`)

## Adding methods to query items

It is possible to add methods to query items in order to write reusable logic about related components.
This will often make systems more readable because low level logic is moved out from them.
It is done by adding `impl` blocks with methods for the `-Item`, `-ReadOnlyItem`, `-ContiguousItem` or `ContiguousReadOnlyItem`
generated structs.

```
# use bevy_ecs::prelude::*;
# use bevy_ecs::query::QueryData;
#
#[derive(Component)]
struct Health(f32);

#[derive(Component)]
struct Buff(f32);

#[derive(QueryData)]
#[query_data(mutable)]
struct HealthQuery {
    health: &'static mut Health,
    buff: Option<&'static mut Buff>,
}

// `HealthQueryItem` is only available when accessing the query with mutable methods.
impl<'w, 's> HealthQueryItem<'w, 's> {
    fn damage(&mut self, value: f32) {
        self.health.0 -= value;
    }

    fn total(&self) -> f32 {
        self.health.0 + self.buff.as_deref().map_or(0.0, |Buff(buff)| *buff)
    }
}

// `HealthQueryReadOnlyItem` is only available when accessing the query with immutable methods.
impl<'w, 's> HealthQueryReadOnlyItem<'w, 's> {
    fn total(&self) -> f32 {
        self.health.0 + self.buff.map_or(0.0, |Buff(buff)| *buff)
    }
}

fn my_system(mut health_query: Query<HealthQuery>) {
    // The item returned by the iterator is of type `HealthQueryReadOnlyItem`.
    for health in health_query.iter() {
        println!("Total: {}", health.total());
    }
    // The item returned by the iterator is of type `HealthQueryItem`.
    for mut health in &mut health_query {
        health.damage(1.0);
        println!("Total (mut): {}", health.total());
    }
}
# bevy_ecs::system::assert_is_system(my_system);
```

## Deriving traits for query items

The `QueryData` derive macro does not automatically implement the traits of the struct to the query item types.
Something similar can be done by using the `#[query_data(derive(...))]` attribute.
This will apply the listed derivable traits to the query item structs.

```
# use bevy_ecs::prelude::*;
# use bevy_ecs::query::QueryData;
#
# #[derive(Component, Debug)]
# struct ComponentA;
#
#[derive(QueryData)]
#[query_data(mutable, derive(Debug), contiguous(all))]
struct CustomQuery {
    component_a: &'static ComponentA,
}

// This function statically checks that `T` implements `Debug`.
fn assert_debug<T: std::fmt::Debug>() {}

assert_debug::<CustomQueryItem>();
assert_debug::<CustomQueryReadOnlyItem>();
assert_debug::<CustomQueryContiguousItem>();
assert_debug::<CustomQueryReadOnlyContiguousItem>();
```

## Query composition

It is possible to use any `QueryData` as a field of another one.
This means that a `QueryData` can also be used as a subquery, potentially in multiple places.

```
# use bevy_ecs::prelude::*;
# use bevy_ecs::query::QueryData;
#
# #[derive(Component)]
# struct ComponentA;
# #[derive(Component)]
# struct ComponentB;
# #[derive(Component)]
# struct ComponentC;
#
#[derive(QueryData)]
struct SubQuery {
    component_a: &'static ComponentA,
    component_b: &'static ComponentB,
}

#[derive(QueryData)]
struct MyQuery {
    subquery: SubQuery,
    component_c: &'static ComponentC,
}
```

# Generic Queries

When writing generic code, it is often necessary to use [`PhantomData`]
to constrain type parameters. Since `QueryData` is implemented for all
`PhantomData<T>` types, this pattern can be used with this macro.

```
# use bevy_ecs::{prelude::*, query::QueryData};
# use std::marker::PhantomData;
#[derive(QueryData)]
pub struct GenericQuery<T> {
    id: Entity,
    marker: PhantomData<T>,
}
# fn my_system(q: Query<GenericQuery<()>>) {}
# bevy_ecs::system::assert_is_system(my_system);
```

# Safety

- Component access of `Self::ReadOnly` must be a subset of `Self`
  and `Self::ReadOnly` must match exactly the same archetypes/tables as `Self`
- `IS_READ_ONLY` must be `true` if and only if `Self: ReadOnlyQueryData`

[`ReadOnly`]: Self::ReadOnly

**Methods:**

- `IS_READ_ONLY`: True if this query is read-only and may not perform mutable access.
- `IS_ARCHETYPAL`: Returns true if (and only if) this query data relies strictly on archetypes to limit which
- `ReadOnly`: The read-only variant of this [`QueryData`], which satisfies the [`ReadOnlyQueryData`] trait.
- `Item`: The item returned by this [`WorldQuery`]
- `shrink`: This function manually implements subtyping for the query items.
- `provide_extra_access`: Offers additional access above what we requested in `update_component_access`.
- `fetch`: Fetch [`Self::Item`](`QueryData::Item`) for either the given `entity` in the current [`Table`],
- `iter_access`: Returns an iterator over the access needed by [`QueryData::fetch`]. Access conflicts are usually



## bevy_ecs::query::fetch::QueryItem

*Type Alias*: `<Q as QueryData>::Item`

The item type returned when a [`WorldQuery`] is iterated over



## bevy_ecs::query::fetch::ROQueryItem

*Type Alias*: `QueryItem<'w, 's, <D as QueryData>::ReadOnly>`

The read-only variant of the item type returned when a [`QueryData`] is iterated over immutably



## bevy_ecs::query::fetch::ReadFetch

*Struct*

The [`WorldQuery::Fetch`] type for `& T`.

**Generic Parameters:**
- 'w
- T

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ecs::query::fetch::ReadOnlyQueryData

*Trait*

A [`QueryData`] that is read only.

# Safety

This must only be implemented for read-only [`QueryData`]'s.



## bevy_ecs::query::fetch::ReleaseStateQueryData

*Trait*

A [`QueryData`] that does not borrow from its [`QueryState`].

This is implemented by most `QueryData` types.
The main exceptions are [`FilteredEntityRef`], [`FilteredEntityMut`], [`EntityRefExcept`], and [`EntityMutExcept`],
which borrow an access list from their query state.
Consider using a full [`EntityRef`] or [`EntityMut`] if you would need those.

**Methods:**

- `release_state`: Releases the borrow from the query state by converting an item to have a `'static` state lifetime.



## bevy_ecs::query::fetch::SingleEntityQueryData

*Trait*

A [`QueryData`] that only accesses data from the current entity, the one passed to [`QueryData::fetch`].

This is used as a bound in [`EntityRef::get_components`] and related APIs,
since they only have access to a single entity.

# Safety

This [`QueryData`] must only access data from the current entity, and not any other entities.



## bevy_ecs::query::fetch::SpawnDetails

*Struct*

The `SpawnDetails` query parameter fetches the [`Tick`] the entity was spawned at.

To evaluate whether the spawn happened since the last time the system ran, the system
param [`SystemChangeTick`](bevy_ecs::system::SystemChangeTick) needs to be used.

If the query should filter for spawned entities instead, use the
[`Spawned`](bevy_ecs::query::Spawned) query filter instead.

# Examples

```
# use bevy_ecs::component::Component;
# use bevy_ecs::entity::Entity;
# use bevy_ecs::system::Query;
# use bevy_ecs::query::Spawned;
# use bevy_ecs::query::SpawnDetails;

fn print_spawn_details(query: Query<(Entity, SpawnDetails)>) {
    for (entity, spawn_details) in &query {
        if spawn_details.is_spawned() {
            print!("new ");
        }
        print!(
            "entity {:?} spawned at {:?}",
            entity,
            spawn_details.spawn_tick()
        );
        match spawn_details.spawned_by().into_option() {
            Some(location) => println!(" by {:?}", location),
            None => println!()
        }
    }
}

# bevy_ecs::system::assert_is_system(print_spawn_details);
```

**Methods:**

- `fn is_spawned(self: Self) -> bool` - Returns `true` if the entity spawned since the last time this system ran.
- `fn is_spawned_after(self: Self, other: Tick) -> bool` - Returns `true` if the entity spawned after the `other` tick.
- `fn spawn_tick(self: Self) -> Tick` - Returns the `Tick` this entity spawned at.
- `fn spawned_by(self: Self) -> MaybeLocation` - Returns the source code location from which this entity has been spawned.

**Traits:** IterQueryData, Copy, ReadOnlyQueryData, SingleEntityQueryData, ArchetypeQueryData

**Trait Implementations:**

- **QueryData**
  - `fn shrink<'wlong, 'wshort, 's>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn fetch<'w, 's>(_state: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, _table_row: TableRow) -> Option<<Self as >::Item>`
  - `fn iter_access(_state: &<Self as >::State) -> impl Trait`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, _state: &'s <Self as >::State, last_run: Tick, this_run: Tick) -> <Self as >::Fetch`
  - `fn set_archetype<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _archetype: &'w Archetype, _table: &'w Table)`
  - `fn set_table<'w, 's>(_fetch: & mut <Self as >::Fetch, _state: &'s <Self as >::State, _table: &'w Table)`
  - `fn update_component_access(_state: &<Self as >::State, _access: & mut FilteredAccess)`
  - `fn init_nested_access(_state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(_world: & mut World)`
  - `fn get_state(_components: &Components) -> Option<()>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(_state: &<Self as >::State, _set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(_state: & mut <Self as >::State, _world: UnsafeWorldCell)`
- **ReleaseStateQueryData**
  - `fn release_state<'w>(item: <Self as >::Item) -> <Self as >::Item`



## bevy_ecs::query::fetch::WriteFetch

*Struct*

The [`WorldQuery::Fetch`] type for `&mut T`.

**Generic Parameters:**
- 'w
- T

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



