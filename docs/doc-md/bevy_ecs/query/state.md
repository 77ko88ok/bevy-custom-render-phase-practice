**bevy_ecs > query > state**

# Module: query::state

## Contents

**Structs**

- [`QueryState`](#querystate) - Provides scoped access to a [`World`] state according to a given [`QueryData`] and [`QueryFilter`].

---

## bevy_ecs::query::state::QueryState

*Struct*

Provides scoped access to a [`World`] state according to a given [`QueryData`] and [`QueryFilter`].

This data is cached between system runs, and is used to:
- store metadata about which [`Table`] or [`Archetype`] are matched by the query. "Matched" means
  that the query will iterate over the data in the matched table/archetype.
- cache the [`State`] needed to compute the [`Fetch`] struct used to retrieve data
  from a specific [`Table`] or [`Archetype`]
- build iterators that can iterate over the query results

[`State`]: crate::query::world_query::WorldQuery::State
[`Fetch`]: crate::query::world_query::WorldQuery::Fetch
[`Table`]: crate::storage::Table

# Safety

If the query is not read-only,
then before calling any other methods on a new `QueryState`
other than [`QueryState::update_archetypes`], [`QueryState::update_archetypes_unsafe_world_cell`],
[`Self::init_access`] must be called.

**Generic Parameters:**
- D
- F

**Methods:**

- `fn as_readonly(self: &Self) -> &QueryState<<D as >::ReadOnly, F>` - Converts this `QueryState` reference to a `QueryState` that does not access anything mutably.
- `fn component_access(self: &Self) -> &FilteredAccess` - Returns the components accessed by this query.
- `fn matched_tables(self: &Self) -> impl Trait` - Returns the tables matched by this query.
- `fn matched_archetypes(self: &Self) -> impl Trait` - Returns the archetypes matched by this query.
- `fn new_unchecked(world: & mut World) -> Self` - Creates a new [`QueryState`] from a given [`World`] and inherits the result of `world.id()`.
- `fn init_access(self: &Self, system_name: Option<&str>, component_access_set: & mut FilteredAccessSet, world: UnsafeWorldCell)` - Adds all access from this query and any nested queries to the `component_access_set`.
- `fn new(world: & mut World) -> Self` - Creates a new [`QueryState`] from a given [`World`] and inherits the result of `world.id()`.
- `fn try_new(world: &World) -> Option<Self>` - Creates a new [`QueryState`] from an immutable [`World`] reference and inherits the result of `world.id()`.
- `fn from_builder(builder: & mut QueryBuilder<D, F>) -> Self` - Creates a new [`QueryState`] from a given [`QueryBuilder`] and inherits its [`FilteredAccess`].
- `fn query<'w, 's>(self: &'s  mut Self, world: &'w World) -> Query<'w, 's, <D as >::ReadOnly, F>` - Creates a [`Query`] from the given [`QueryState`] and [`World`].
- `fn query_manual<'w, 's>(self: &'s Self, world: &'w World) -> Query<'w, 's, <D as >::ReadOnly, F>` - Creates a [`Query`] from the given [`QueryState`] and [`World`].
- `fn query_mut<'w, 's, impl Into<DeferredWorld<'w>>>(self: &'s  mut Self, world: impl Trait) -> Query<'w, 's, D, F>` - Creates a [`Query`] from the given [`QueryState`] and [`World`].
- `fn query_unchecked<'w, 's>(self: &'s  mut Self, world: UnsafeWorldCell<'w>) -> Query<'w, 's, D, F>` - Creates a [`Query`] from the given [`QueryState`] and [`World`].
- `fn query_unchecked_manual<'w, 's>(self: &'s Self, world: UnsafeWorldCell<'w>) -> Query<'w, 's, D, F>` - Creates a [`Query`] from the given [`QueryState`] and [`World`].
- `fn query_unchecked_with_ticks<'w, 's>(self: &'s  mut Self, world: UnsafeWorldCell<'w>, last_run: Tick, this_run: Tick) -> Query<'w, 's, D, F>` - Creates a [`Query`] from the given [`QueryState`] and [`World`].
- `fn query_unchecked_manual_with_ticks<'w, 's>(self: &'s Self, world: UnsafeWorldCell<'w>, last_run: Tick, this_run: Tick) -> Query<'w, 's, D, F>` - Creates a [`Query`] from the given [`QueryState`] and [`World`].
- `fn is_empty(self: &Self, world: &World, last_run: Tick, this_run: Tick) -> bool` - Checks if the query is empty for the given [`World`], where the last change and current tick are given.
- `fn contains(self: &Self, entity: Entity, world: &World, last_run: Tick, this_run: Tick) -> bool` - Returns `true` if the given [`Entity`] matches the query.
- `fn update_archetypes(self: & mut Self, world: &World)` - Updates the state's internal view of the [`World`]'s archetypes. If this is not called before querying data,
- `fn update_archetypes_unsafe_world_cell(self: & mut Self, world: UnsafeWorldCell)` - Updates the state's internal view of the `world`'s archetypes. If this is not called before querying data,
- `fn validate_world(self: &Self, world_id: WorldId)` - # Panics
- `fn new_archetype(self: & mut Self, archetype: &Archetype)` - Update the current [`QueryState`] with information from the provided [`Archetype`]
- `fn matches_component_set<impl Fn(ComponentId) -> bool>(self: &Self, set_contains_id: &impl Trait) -> bool` - Returns `true` if this query matches a set of components. Otherwise, returns `false`.
- `fn transmute<'a, NewD, impl Into<UnsafeWorldCell<'a>>>(self: &Self, world: impl Trait) -> QueryState<NewD>` - Use this to transform a [`QueryState`] into a more generic [`QueryState`].
- `fn transmute_filtered<'a, NewD, NewF, impl Into<UnsafeWorldCell<'a>>>(self: &Self, world: impl Trait) -> QueryState<NewD, NewF>` - Creates a new [`QueryState`] with the same underlying [`FilteredAccess`], matched tables and archetypes
- `fn join<'a, OtherD, NewD, impl Into<UnsafeWorldCell<'a>>>(self: &Self, world: impl Trait, other: &QueryState<OtherD>) -> QueryState<NewD, ()>` - Use this to combine two queries. The data accessed will be the intersection
- `fn join_filtered<'a, OtherD, OtherF, NewD, NewF, impl Into<UnsafeWorldCell<'a>>>(self: &Self, world: impl Trait, other: &QueryState<OtherD, OtherF>) -> QueryState<NewD, NewF>` - Use this to combine two queries. The data accessed will be the intersection
- `fn get<'w>(self: & mut Self, world: &'w World, entity: Entity) -> Result<ROQueryItem<'w, D>, QueryEntityError>` - Gets the query result for the given [`World`] and [`Entity`].
- `fn get_many<'w, const N>(self: & mut Self, world: &'w World, entities: [Entity; N]) -> Result<[ROQueryItem<'w, D>; N], QueryEntityError>` - Returns the read-only query results for the given array of [`Entity`].
- `fn get_many_unique<'w, const N>(self: & mut Self, world: &'w World, entities: UniqueEntityArray<N>) -> Result<[ROQueryItem<'w, D>; N], QueryEntityError>` - Returns the read-only query results for the given [`UniqueEntityArray`].
- `fn get_mut<'w>(self: & mut Self, world: &'w  mut World, entity: Entity) -> Result<<D as >::Item, QueryEntityError>` - Gets the query result for the given [`World`] and [`Entity`].
- `fn get_many_mut<'w, const N>(self: & mut Self, world: &'w  mut World, entities: [Entity; N]) -> Result<[<D as >::Item; N], QueryEntityError>` - Returns the query results for the given array of [`Entity`].
- `fn get_many_unique_mut<'w, const N>(self: & mut Self, world: &'w  mut World, entities: UniqueEntityArray<N>) -> Result<[<D as >::Item; N], QueryEntityError>` - Returns the query results for the given [`UniqueEntityArray`].
- `fn get_manual<'w>(self: &Self, world: &'w World, entity: Entity) -> Result<ROQueryItem<'w, D>, QueryEntityError>` - Gets the query result for the given [`World`] and [`Entity`].
- `fn get_unchecked<'w>(self: & mut Self, world: UnsafeWorldCell<'w>, entity: Entity) -> Result<<D as >::Item, QueryEntityError>` - Gets the query result for the given [`World`] and [`Entity`].
- `fn iter<'w, 's>(self: &'s  mut Self, world: &'w World) -> QueryIter<'w, 's, <D as >::ReadOnly, F>` - Returns an [`Iterator`] over the query results for the given [`World`].
- `fn iter_mut<'w, 's>(self: &'s  mut Self, world: &'w  mut World) -> QueryIter<'w, 's, D, F>` - Returns an [`Iterator`] over the query results for the given [`World`].
- `fn iter_manual<'w, 's>(self: &'s Self, world: &'w World) -> QueryIter<'w, 's, <D as >::ReadOnly, F>` - Returns an [`Iterator`] over the query results for the given [`World`] without updating the query's archetypes.
- `fn iter_combinations<'w, 's, const K>(self: &'s  mut Self, world: &'w World) -> QueryCombinationIter<'w, 's, <D as >::ReadOnly, F, K>` - Returns an [`Iterator`] over all possible combinations of `K` query results without repetition.
- `fn iter_combinations_mut<'w, 's, const K>(self: &'s  mut Self, world: &'w  mut World) -> QueryCombinationIter<'w, 's, D, F, K>` - Returns an [`Iterator`] over all possible combinations of `K` query results without repetition.
- `fn iter_many<'w, 's, EntityList>(self: &'s  mut Self, world: &'w World, entities: EntityList) -> QueryManyIter<'w, 's, <D as >::ReadOnly, F, <EntityList as >::IntoIter>` - Returns an [`Iterator`] over the read-only query items generated from an [`Entity`] list.
- `fn iter_many_manual<'w, 's, EntityList>(self: &'s Self, world: &'w World, entities: EntityList) -> QueryManyIter<'w, 's, <D as >::ReadOnly, F, <EntityList as >::IntoIter>` - Returns an [`Iterator`] over the read-only query items generated from an [`Entity`] list.
- `fn iter_many_mut<'w, 's, EntityList>(self: &'s  mut Self, world: &'w  mut World, entities: EntityList) -> QueryManyIter<'w, 's, D, F, <EntityList as >::IntoIter>` - Returns an iterator over the query items generated from an [`Entity`] list.
- `fn iter_many_unique<'w, 's, EntityList>(self: &'s  mut Self, world: &'w World, entities: EntityList) -> QueryManyUniqueIter<'w, 's, <D as >::ReadOnly, F, <EntityList as >::IntoIter>` - Returns an [`Iterator`] over the unique read-only query items generated from an [`EntitySet`].
- `fn iter_many_unique_manual<'w, 's, EntityList>(self: &'s Self, world: &'w World, entities: EntityList) -> QueryManyUniqueIter<'w, 's, <D as >::ReadOnly, F, <EntityList as >::IntoIter>` - Returns an [`Iterator`] over the unique read-only query items generated from an [`EntitySet`].
- `fn iter_many_unique_mut<'w, 's, EntityList>(self: &'s  mut Self, world: &'w  mut World, entities: EntityList) -> QueryManyUniqueIter<'w, 's, D, F, <EntityList as >::IntoIter>` - Returns an iterator over the unique query items generated from an [`EntitySet`].
- `fn iter_unchecked<'w, 's>(self: &'s  mut Self, world: UnsafeWorldCell<'w>) -> QueryIter<'w, 's, D, F>` - Returns an [`Iterator`] over the query results for the given [`World`].
- `fn iter_combinations_unchecked<'w, 's, const K>(self: &'s  mut Self, world: UnsafeWorldCell<'w>) -> QueryCombinationIter<'w, 's, D, F, K>` - Returns an [`Iterator`] over all possible combinations of `K` query results for the
- `fn par_iter<'w, 's>(self: &'s  mut Self, world: &'w World) -> QueryParIter<'w, 's, <D as >::ReadOnly, F>` - Returns a parallel iterator over the query results for the given [`World`].
- `fn par_iter_mut<'w, 's>(self: &'s  mut Self, world: &'w  mut World) -> QueryParIter<'w, 's, D, F>` - Returns a parallel iterator over the query results for the given [`World`].
- `fn contiguous_iter<'w, 's>(self: &'s  mut Self, world: &'w World) -> Result<QueryContiguousIter<'w, 's, <D as >::ReadOnly, F>, QueryNotDenseError>` - Returns a contiguous iterator over the query results for the given [`World`] or [`Err`] with [`QueryNotDenseError`] if
- `fn contiguous_iter_mut<'w, 's>(self: &'s  mut Self, world: &'w  mut World) -> Result<QueryContiguousIter<'w, 's, D, F>, QueryNotDenseError>` - Returns a contiguous iterator over the query results for the given [`World`] or [`Err`] with [`QueryNotDenseError`] if
- `fn contiguous_par_iter<'w, 's>(self: &'s  mut Self, world: &'w World) -> Result<QueryContiguousParIter<'w, 's, <D as >::ReadOnly, F>, QueryNotDenseError>` - Returns a parallel contiguous iterator over the query results for the
- `fn contiguous_par_iter_mut<'w, 's>(self: &'s  mut Self, world: &'w  mut World) -> Result<QueryContiguousParIter<'w, 's, D, F>, QueryNotDenseError>` - Returns a parallel contiguous iterator over the query results for the
- `fn single<'w>(self: & mut Self, world: &'w World) -> Result<ROQueryItem<'w, D>, QuerySingleError>` - Returns a single immutable query result when there is exactly one entity matching
- `fn single_mut<'w>(self: & mut Self, world: &'w  mut World) -> Result<<D as >::Item, QuerySingleError>` - Returns a single mutable query result when there is exactly one entity matching
- `fn single_unchecked<'w>(self: & mut Self, world: UnsafeWorldCell<'w>) -> Result<<D as >::Item, QuerySingleError>` - Returns a query result when there is exactly one entity matching the query.
- `fn single_unchecked_manual<'w>(self: &Self, world: UnsafeWorldCell<'w>, last_run: Tick, this_run: Tick) -> Result<<D as >::Item, QuerySingleError>` - Returns a query result when there is exactly one entity matching the query,

**Trait Implementations:**

- **SystemParamBuilder**
  - `fn build(self: Self, world: & mut World) -> QueryState<D, F>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **From**
  - `fn from(value: QueryBuilder<D, F>) -> Self`
- **FromWorld**
  - `fn from_world(world: & mut World) -> Self`



