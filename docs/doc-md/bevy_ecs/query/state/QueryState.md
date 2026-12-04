**bevy_ecs > query > state > QueryState**

# Module: query::state::QueryState

## Contents

**Functions**

- [`contiguous_iter`](#contiguous_iter) - Returns a contiguous iterator over the query results for the given [`World`] or [`Err`] with [`QueryNotDenseError`] if
- [`contiguous_par_iter`](#contiguous_par_iter) - Returns a parallel contiguous iterator over the query results for the
- [`contiguous_par_iter_mut`](#contiguous_par_iter_mut) - Returns a parallel contiguous iterator over the query results for the
- [`from_builder`](#from_builder) - Creates a new [`QueryState`] from a given [`QueryBuilder`] and inherits its [`FilteredAccess`].
- [`get`](#get) - Gets the query result for the given [`World`] and [`Entity`].
- [`get_manual`](#get_manual) - Gets the query result for the given [`World`] and [`Entity`].
- [`get_many`](#get_many) - Returns the read-only query results for the given array of [`Entity`].
- [`get_many_mut`](#get_many_mut) - Returns the query results for the given array of [`Entity`].
- [`get_mut`](#get_mut) - Gets the query result for the given [`World`] and [`Entity`].
- [`init_access`](#init_access) - Adds all access from this query and any nested queries to the `component_access_set`.
- [`iter_combinations_mut`](#iter_combinations_mut) - Returns an [`Iterator`] over all possible combinations of `K` query results without repetition.
- [`iter_manual`](#iter_manual) - Returns an [`Iterator`] over the query results for the given [`World`] without updating the query's archetypes.
- [`iter_many`](#iter_many) - Returns an [`Iterator`] over the read-only query items generated from an [`Entity`] list.
- [`iter_many_manual`](#iter_many_manual) - Returns an [`Iterator`] over the read-only query items generated from an [`Entity`] list.
- [`iter_many_mut`](#iter_many_mut) - Returns an iterator over the query items generated from an [`Entity`] list.
- [`iter_many_unique_mut`](#iter_many_unique_mut) - Returns an iterator over the unique query items generated from an [`EntitySet`].
- [`iter_mut`](#iter_mut) - Returns an [`Iterator`] over the query results for the given [`World`].
- [`new`](#new) - Creates a new [`QueryState`] from a given [`World`] and inherits the result of `world.id()`.
- [`par_iter`](#par_iter) - Returns a parallel iterator over the query results for the given [`World`].
- [`par_iter_mut`](#par_iter_mut) - Returns a parallel iterator over the query results for the given [`World`].
- [`query`](#query) - Creates a [`Query`] from the given [`QueryState`] and [`World`].
- [`query_mut`](#query_mut) - Creates a [`Query`] from the given [`QueryState`] and [`World`].
- [`query_unchecked`](#query_unchecked) - Creates a [`Query`] from the given [`QueryState`] and [`World`].
- [`query_unchecked_with_ticks`](#query_unchecked_with_ticks) - Creates a [`Query`] from the given [`QueryState`] and [`World`].
- [`single_mut`](#single_mut) - Returns a single mutable query result when there is exactly one entity matching
- [`update_archetypes`](#update_archetypes) - Updates the state's internal view of the [`World`]'s archetypes. If this is not called before querying data,
- [`update_archetypes_unsafe_world_cell`](#update_archetypes_unsafe_world_cell) - Updates the state's internal view of the `world`'s archetypes. If this is not called before querying data,

---

## bevy_ecs::query::state::QueryState::contiguous_iter

*Function*

Returns a contiguous iterator over the query results for the given [`World`] or [`Err`] with [`QueryNotDenseError`] if
the query is not dense hence not contiguously iterable.

```rust
fn contiguous_iter<'w, 's>(self: &'s  mut Self, world: &'w World) -> Result<QueryContiguousIter<'w, 's, <D as >::ReadOnly, F>, QueryNotDenseError>
```



## bevy_ecs::query::state::QueryState::contiguous_par_iter

*Function*

Returns a parallel contiguous iterator over the query results for the
given [`World`] or [`Err`] with [`QueryNotDenseError`] if the query is
not dense hence not contiguously iterable.

This can only be called for read-only queries. See
[`Self::contiguous_par_iter_mut`] for queries that may write to the
components.

Note that you must use the [`QueryContiguousParIter::for_each`] method
to iterate over the results. See [`Self::contiguous_par_iter_mut`] for
an example.

# Panics
The [`ComputeTaskPool`] is not initialized. If using this from a query
that is being initialized and run from the ECS scheduler, this should
never panic.

[`ComputeTaskPool`]: bevy_tasks::ComputeTaskPool

```rust
fn contiguous_par_iter<'w, 's>(self: &'s  mut Self, world: &'w World) -> Result<QueryContiguousParIter<'w, 's, <D as >::ReadOnly, F>, QueryNotDenseError>
```



## bevy_ecs::query::state::QueryState::contiguous_par_iter_mut

*Function*

Returns a parallel contiguous iterator over the query results for the
given [`World`] or [`Err`] with [`QueryNotDenseError`] if the query is
not dense hence not contiguously iterable.

This version of the method is for mutable queries. For read-only
queries, see [`Self::contiguous_par_iter`].

# Examples

```
use bevy_ecs::prelude::*;
use bevy_ecs::query::QueryEntityError;

#[derive(Component, PartialEq, Debug)]
struct A(usize);

# bevy_tasks::ComputeTaskPool::get_or_init(|| bevy_tasks::TaskPool::new());

let mut world = World::new();

# let entities: Vec<Entity> = (0..3).map(|i| world.spawn(A(i)).id()).collect();
# let entities: [Entity; 3] = entities.try_into().unwrap();

let mut query_state = world.query::<&mut A>();

query_state.contiguous_par_iter_mut(&mut world).unwrap().for_each(|mut batch| {
    for a in batch {
        a.0 += 5;
    }
});

# let component_values = query_state.get_many(&world, entities).unwrap();

# assert_eq!(component_values, [&A(5), &A(6), &A(7)]);

# let wrong_entity = Entity::from_raw_u32(57).unwrap();
# let invalid_entity = world.spawn_empty().id();

# assert_eq!(match query_state.get_many(&mut world, [wrong_entity]).unwrap_err() {QueryEntityError::NotSpawned(error) => error.entity(), _ => panic!()}, wrong_entity);
assert_eq!(match query_state.get_many_mut(&mut world, [invalid_entity]).unwrap_err() {QueryEntityError::QueryDoesNotMatch(entity, _) => entity, _ => panic!()}, invalid_entity);
# assert_eq!(query_state.get_many_mut(&mut world, [entities[0], entities[0]]).unwrap_err(), QueryEntityError::AliasedMutability(entities[0]));
```

# Panics
The [`ComputeTaskPool`] is not initialized. If using this from a query
that is being initialized and run from the ECS scheduler, this should
never panic.

[`ComputeTaskPool`]: bevy_tasks::ComputeTaskPool

```rust
fn contiguous_par_iter_mut<'w, 's>(self: &'s  mut Self, world: &'w  mut World) -> Result<QueryContiguousParIter<'w, 's, D, F>, QueryNotDenseError>
```



## bevy_ecs::query::state::QueryState::from_builder

*Function*

Creates a new [`QueryState`] from a given [`QueryBuilder`] and inherits its [`FilteredAccess`].

```rust
fn from_builder(builder: & mut QueryBuilder<D, F>) -> Self
```



## bevy_ecs::query::state::QueryState::get

*Function*

Gets the query result for the given [`World`] and [`Entity`].

This can only be called for read-only queries, see [`Self::get_mut`] for write-queries.

If you need to get multiple items at once but get borrowing errors,
consider using [`Self::update_archetypes`] followed by multiple [`Self::get_manual`] calls,
or making a single call with [`Self::get_many`]  or [`Self::iter_many`].

This is always guaranteed to run in `O(1)` time.

```rust
fn get<'w>(self: & mut Self, world: &'w World, entity: Entity) -> Result<ROQueryItem<'w, D>, QueryEntityError>
```



## bevy_ecs::query::state::QueryState::get_manual

*Function*

Gets the query result for the given [`World`] and [`Entity`].

This method is slightly more efficient than [`QueryState::get`] in some situations, since
it does not update this instance's internal cache. This method will return an error if `entity`
belongs to an archetype that has not been cached.

To ensure that the cache is up to date, call [`QueryState::update_archetypes`] before this method.
The cache is also updated in [`QueryState::new`], `QueryState::get`, or any method with mutable
access to `self`.

This can only be called for read-only queries, see [`Self::get_mut`] for mutable queries.

This is always guaranteed to run in `O(1)` time.

```rust
fn get_manual<'w>(self: &Self, world: &'w World, entity: Entity) -> Result<ROQueryItem<'w, D>, QueryEntityError>
```



## bevy_ecs::query::state::QueryState::get_many

*Function*

Returns the read-only query results for the given array of [`Entity`].

In case of a nonexisting entity or mismatched component, a [`QueryEntityError`] is
returned instead.

Note that the unlike [`QueryState::get_many_mut`], the entities passed in do not need to be unique.

# Examples

```
use bevy_ecs::prelude::*;
use bevy_ecs::query::QueryEntityError;

#[derive(Component, PartialEq, Debug)]
struct A(usize);

let mut world = World::new();
let entity_vec: Vec<Entity> = (0..3).map(|i|world.spawn(A(i)).id()).collect();
let entities: [Entity; 3] = entity_vec.try_into().unwrap();

world.spawn(A(73));

let mut query_state = world.query::<&A>();

let component_values = query_state.get_many(&world, entities).unwrap();

assert_eq!(component_values, [&A(0), &A(1), &A(2)]);

let wrong_entity = Entity::from_raw_u32(365).unwrap();

assert_eq!(match query_state.get_many(&mut world, [wrong_entity]).unwrap_err() {QueryEntityError::NotSpawned(error) => error.entity(), _ => panic!()}, wrong_entity);
```

```rust
fn get_many<'w, const N>(self: & mut Self, world: &'w World, entities: [Entity; N]) -> Result<[ROQueryItem<'w, D>; N], QueryEntityError>
```



## bevy_ecs::query::state::QueryState::get_many_mut

*Function*

Returns the query results for the given array of [`Entity`].

In case of a nonexisting entity or mismatched component, a [`QueryEntityError`] is
returned instead.

```
use bevy_ecs::prelude::*;
use bevy_ecs::query::QueryEntityError;

#[derive(Component, PartialEq, Debug)]
struct A(usize);

let mut world = World::new();

let entities: Vec<Entity> = (0..3).map(|i|world.spawn(A(i)).id()).collect();
let entities: [Entity; 3] = entities.try_into().unwrap();

world.spawn(A(73));

let mut query_state = world.query::<&mut A>();

let mut mutable_component_values = query_state.get_many_mut(&mut world, entities).unwrap();

for mut a in &mut mutable_component_values {
    a.0 += 5;
}

let component_values = query_state.get_many(&world, entities).unwrap();

assert_eq!(component_values, [&A(5), &A(6), &A(7)]);

let wrong_entity = Entity::from_raw_u32(57).unwrap();
let invalid_entity = world.spawn_empty().id();

assert_eq!(match query_state.get_many(&mut world, [wrong_entity]).unwrap_err() {QueryEntityError::NotSpawned(error) => error.entity(), _ => panic!()}, wrong_entity);
assert_eq!(match query_state.get_many_mut(&mut world, [invalid_entity]).unwrap_err() {QueryEntityError::QueryDoesNotMatch(entity, _) => entity, _ => panic!()}, invalid_entity);
assert_eq!(query_state.get_many_mut(&mut world, [entities[0], entities[0]]).unwrap_err(), QueryEntityError::AliasedMutability(entities[0]));
```

```rust
fn get_many_mut<'w, const N>(self: & mut Self, world: &'w  mut World, entities: [Entity; N]) -> Result<[<D as >::Item; N], QueryEntityError>
```



## bevy_ecs::query::state::QueryState::get_mut

*Function*

Gets the query result for the given [`World`] and [`Entity`].

This is always guaranteed to run in `O(1)` time.

```rust
fn get_mut<'w>(self: & mut Self, world: &'w  mut World, entity: Entity) -> Result<<D as >::Item, QueryEntityError>
```



## bevy_ecs::query::state::QueryState::init_access

*Function*

Adds all access from this query and any nested queries to the `component_access_set`.
Panics if the access from this query and any nested queries conflict with each other
or with any previous access.

```rust
fn init_access(self: &Self, system_name: Option<&str>, component_access_set: & mut FilteredAccessSet, world: UnsafeWorldCell)
```



## bevy_ecs::query::state::QueryState::iter_combinations_mut

*Function*

Returns an [`Iterator`] over all possible combinations of `K` query results without repetition.

A combination is an arrangement of a collection of items where order does not matter.

`K` is the number of items that make up each subset, and the number of items returned by the iterator.
`N` is the number of total entities output by query.

For example, given the list [1, 2, 3, 4], where `K` is 2, the combinations without repeats are
[1, 2], [1, 3], [1, 4], [2, 3], [2, 4], [3, 4].
And in this case, `N` would be defined as 4 since the size of the input list is 4.

 For combinations of size `K` of query taking `N` inputs, you will get:
- if `K == N`: one combination of all query results
- if `K < N`: all possible `K`-sized combinations of query results, without repetition
- if `K > N`: empty set (no `K`-sized combinations exist)

The `iter_combinations_mut` method does not guarantee order of iteration.

```rust
fn iter_combinations_mut<'w, 's, const K>(self: &'s  mut Self, world: &'w  mut World) -> QueryCombinationIter<'w, 's, D, F, K>
```



## bevy_ecs::query::state::QueryState::iter_manual

*Function*

Returns an [`Iterator`] over the query results for the given [`World`] without updating the query's archetypes.
Archetypes must be manually updated before by using [`Self::update_archetypes`].

This iterator is always guaranteed to return results from each matching entity once and only once.
Iteration order is not guaranteed.

This can only be called for read-only queries.

```rust
fn iter_manual<'w, 's>(self: &'s Self, world: &'w World) -> QueryIter<'w, 's, <D as >::ReadOnly, F>
```



## bevy_ecs::query::state::QueryState::iter_many

*Function*

Returns an [`Iterator`] over the read-only query items generated from an [`Entity`] list.

Items are returned in the order of the list of entities.
In case of a nonexisting entity or mismatched component, a [`QueryEntityError`] is generated instead.

If you need to iterate multiple times at once but get borrowing errors,
consider using [`Self::update_archetypes`] followed by multiple [`Self::iter_many_manual`] calls.

# See also

- [`iter_many_mut`](Self::iter_many_mut) to get mutable query items.

```rust
fn iter_many<'w, 's, EntityList>(self: &'s  mut Self, world: &'w World, entities: EntityList) -> QueryManyIter<'w, 's, <D as >::ReadOnly, F, <EntityList as >::IntoIter>
```



## bevy_ecs::query::state::QueryState::iter_many_manual

*Function*

Returns an [`Iterator`] over the read-only query items generated from an [`Entity`] list.

Items are returned in the order of the list of entities.
In case of a nonexisting entity or mismatched component, a [`QueryEntityError`] is generated instead.

If `world` archetypes changed since [`Self::update_archetypes`] was last called,
this will skip entities contained in new archetypes.

This can only be called for read-only queries.

# See also

- [`iter_many`](Self::iter_many) to update archetypes.
- [`iter_manual`](Self::iter_manual) to iterate over all query items.

```rust
fn iter_many_manual<'w, 's, EntityList>(self: &'s Self, world: &'w World, entities: EntityList) -> QueryManyIter<'w, 's, <D as >::ReadOnly, F, <EntityList as >::IntoIter>
```



## bevy_ecs::query::state::QueryState::iter_many_mut

*Function*

Returns an iterator over the query items generated from an [`Entity`] list.

Items are returned in the order of the list of entities.
In case of a nonexisting entity or mismatched component, a [`QueryEntityError`] is generated instead.

```rust
fn iter_many_mut<'w, 's, EntityList>(self: &'s  mut Self, world: &'w  mut World, entities: EntityList) -> QueryManyIter<'w, 's, D, F, <EntityList as >::IntoIter>
```



## bevy_ecs::query::state::QueryState::iter_many_unique_mut

*Function*

Returns an iterator over the unique query items generated from an [`EntitySet`].

Items are returned in the order of the list of entities.
In case of a nonexisting entity or mismatched component, a [`QueryEntityError`] is generated instead.

```rust
fn iter_many_unique_mut<'w, 's, EntityList>(self: &'s  mut Self, world: &'w  mut World, entities: EntityList) -> QueryManyUniqueIter<'w, 's, D, F, <EntityList as >::IntoIter>
```



## bevy_ecs::query::state::QueryState::iter_mut

*Function*

Returns an [`Iterator`] over the query results for the given [`World`].

This iterator is always guaranteed to return results from each matching entity once and only once.
Iteration order is not guaranteed.

```rust
fn iter_mut<'w, 's>(self: &'s  mut Self, world: &'w  mut World) -> QueryIter<'w, 's, D, F>
```



## bevy_ecs::query::state::QueryState::new

*Function*

Creates a new [`QueryState`] from a given [`World`] and inherits the result of `world.id()`.

```rust
fn new(world: & mut World) -> Self
```



## bevy_ecs::query::state::QueryState::par_iter

*Function*

Returns a parallel iterator over the query results for the given [`World`].

This can only be called for read-only queries, see [`par_iter_mut`] for write-queries.

Note that you must use the `for_each` method to iterate over the
results, see [`par_iter_mut`] for an example.

[`par_iter_mut`]: Self::par_iter_mut

```rust
fn par_iter<'w, 's>(self: &'s  mut Self, world: &'w World) -> QueryParIter<'w, 's, <D as >::ReadOnly, F>
```



## bevy_ecs::query::state::QueryState::par_iter_mut

*Function*

Returns a parallel iterator over the query results for the given [`World`].

This can only be called for mutable queries, see [`par_iter`] for read-only-queries.

# Examples

```
use bevy_ecs::prelude::*;
use bevy_ecs::query::QueryEntityError;

#[derive(Component, PartialEq, Debug)]
struct A(usize);

# bevy_tasks::ComputeTaskPool::get_or_init(|| bevy_tasks::TaskPool::new());

let mut world = World::new();

# let entities: Vec<Entity> = (0..3).map(|i| world.spawn(A(i)).id()).collect();
# let entities: [Entity; 3] = entities.try_into().unwrap();

let mut query_state = world.query::<&mut A>();

query_state.par_iter_mut(&mut world).for_each(|mut a| {
    a.0 += 5;
});

# let component_values = query_state.get_many(&world, entities).unwrap();

# assert_eq!(component_values, [&A(5), &A(6), &A(7)]);

# let wrong_entity = Entity::from_raw_u32(57).unwrap();
# let invalid_entity = world.spawn_empty().id();

# assert_eq!(match query_state.get_many(&mut world, [wrong_entity]).unwrap_err() {QueryEntityError::NotSpawned(error) => error.entity(), _ => panic!()}, wrong_entity);
assert_eq!(match query_state.get_many_mut(&mut world, [invalid_entity]).unwrap_err() {QueryEntityError::QueryDoesNotMatch(entity, _) => entity, _ => panic!()}, invalid_entity);
# assert_eq!(query_state.get_many_mut(&mut world, [entities[0], entities[0]]).unwrap_err(), QueryEntityError::AliasedMutability(entities[0]));
```

# Panics
The [`ComputeTaskPool`] is not initialized. If using this from a query that is being
initialized and run from the ECS scheduler, this should never panic.

[`par_iter`]: Self::par_iter
[`ComputeTaskPool`]: bevy_tasks::ComputeTaskPool

```rust
fn par_iter_mut<'w, 's>(self: &'s  mut Self, world: &'w  mut World) -> QueryParIter<'w, 's, D, F>
```



## bevy_ecs::query::state::QueryState::query

*Function*

Creates a [`Query`] from the given [`QueryState`] and [`World`].

This will create read-only queries, see [`Self::query_mut`] for mutable queries.

```rust
fn query<'w, 's>(self: &'s  mut Self, world: &'w World) -> Query<'w, 's, <D as >::ReadOnly, F>
```



## bevy_ecs::query::state::QueryState::query_mut

*Function*

Creates a [`Query`] from the given [`QueryState`] and [`World`].

```rust
fn query_mut<'w, 's, impl Into<DeferredWorld<'w>>>(self: &'s  mut Self, world: impl Trait) -> Query<'w, 's, D, F>
```



## bevy_ecs::query::state::QueryState::query_unchecked

*Function*

Creates a [`Query`] from the given [`QueryState`] and [`World`].

# Safety

This does not check for mutable query correctness. To be safe, make sure mutable queries
have unique access to the components they query.

```rust
fn query_unchecked<'w, 's>(self: &'s  mut Self, world: UnsafeWorldCell<'w>) -> Query<'w, 's, D, F>
```



## bevy_ecs::query::state::QueryState::query_unchecked_with_ticks

*Function*

Creates a [`Query`] from the given [`QueryState`] and [`World`].

# Safety

This does not check for mutable query correctness. To be safe, make sure mutable queries
have unique access to the components they query.

```rust
fn query_unchecked_with_ticks<'w, 's>(self: &'s  mut Self, world: UnsafeWorldCell<'w>, last_run: Tick, this_run: Tick) -> Query<'w, 's, D, F>
```



## bevy_ecs::query::state::QueryState::single_mut

*Function*

Returns a single mutable query result when there is exactly one entity matching
the query.

If the number of query results is not exactly one, a [`QuerySingleError`] is returned
instead.

# Examples

Please see [`Query::single`] for advice on handling the error.

```rust
fn single_mut<'w>(self: & mut Self, world: &'w  mut World) -> Result<<D as >::Item, QuerySingleError>
```



## bevy_ecs::query::state::QueryState::update_archetypes

*Function*

Updates the state's internal view of the [`World`]'s archetypes. If this is not called before querying data,
the results may not accurately reflect what is in the `world`.

This is only required if a `manual` method (such as [`Self::get_manual`]) is being called, and it only needs to
be called if the `world` has been structurally mutated (i.e. added/removed a component or resource). Users using
non-`manual` methods such as [`QueryState::get`] do not need to call this as it will be automatically called for them.

If you have an [`UnsafeWorldCell`] instead of `&World`, consider using [`QueryState::update_archetypes_unsafe_world_cell`].

# Panics

If `world` does not match the one used to call `QueryState::new` for this instance.

```rust
fn update_archetypes(self: & mut Self, world: &World)
```



## bevy_ecs::query::state::QueryState::update_archetypes_unsafe_world_cell

*Function*

Updates the state's internal view of the `world`'s archetypes. If this is not called before querying data,
the results may not accurately reflect what is in the `world`.

This is only required if a `manual` method (such as [`Self::get_manual`]) is being called, and it only needs to
be called if the `world` has been structurally mutated (i.e. added/removed a component or resource). Users using
non-`manual` methods such as [`QueryState::get`] do not need to call this as it will be automatically called for them.

# Note

This method only accesses world metadata.

# Panics

If `world` does not match the one used to call `QueryState::new` for this instance.

```rust
fn update_archetypes_unsafe_world_cell(self: & mut Self, world: UnsafeWorldCell)
```



