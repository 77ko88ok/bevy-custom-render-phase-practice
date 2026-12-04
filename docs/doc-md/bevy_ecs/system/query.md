**bevy_ecs > system > query**

# Module: system::query

## Contents

**Structs**

- [`Populated`](#populated) - [System parameter] that works very much like [`Query`] except it always contains at least one matching entity.
- [`Query`](#query) - A [system parameter] that provides selective access to the [`Component`] data stored in a [`World`].
- [`QueryLens`](#querylens) - Type returned from [`Query::transmute_lens`] containing the new [`QueryState`].
- [`Single`](#single) - [System parameter] that provides access to single entity's components, much like [`Query::single`]/[`Query::single_mut`].

---

## bevy_ecs::system::query::Populated

*Struct*

[System parameter] that works very much like [`Query`] except it always contains at least one matching entity.

This [`SystemParam`](crate::system::SystemParam) fails validation if no matching entities exist.
This will cause the system to be skipped, according to the rules laid out in [`SystemParamValidationError`](crate::system::SystemParamValidationError).

Much like [`Query::is_empty`] the worst case runtime will be `O(n)` where `n` is the number of *potential* matches.
This can be notably expensive for queries that rely on non-archetypal filters such as [`Added`](crate::query::Added),
[`Changed`](crate::query::Changed) of [`Spawned`](crate::query::Spawned) which must individually check each query
result for a match.

See [`Query`] for more details.

If the system doesn't need to perform the query but should still be skipped if it is empty,
you may use the [`any_with_component`](crate::schedule::common_conditions::any_with_component) or [`any_match_filter`](crate::schedule::common_conditions::any_match_filter) run conditions.

[System parameter]: crate::system::SystemParam

**Generic Parameters:**
- 'w
- 's
- D
- F

**Tuple Struct**: `()`

**Methods:**

- `fn into_inner(self: Self) -> Query<'w, 's, D, F>` - Returns the inner item with ownership.

**Traits:** ReadOnlySystemParam

**Trait Implementations:**

- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **SystemParam**
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut SystemMeta, system_access: & mut SystemAccess, world: & mut World)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, system_meta: &SystemMeta, world: UnsafeWorldCell<'w>, change_tick: Tick) -> Result<<Self as >::Item, SystemParamValidationError>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_ecs::system::query::Query

*Struct*

A [system parameter] that provides selective access to the [`Component`] data stored in a [`World`].

Queries enable systems to access [entity identifiers] and [components] without requiring direct access to the [`World`].
Its iterators and getter methods return *query items*, which are types containing data related to an entity.

`Query` is a generic data structure that accepts two type parameters:

- **`D` (query data)**:
  The type of data fetched by the query, which will be returned as the query item.
  Only entities that match the requested data will generate an item.
  Must implement the [`QueryData`] trait.
- **`F` (query filter)**:
  An optional set of conditions that determine whether query items should be kept or discarded.
  This defaults to [`unit`], which means no additional filters will be applied.
  Must implement the [`QueryFilter`] trait.

[system parameter]: crate::system::SystemParam
[`Component`]: crate::component::Component
[`World`]: crate::world::World
[entity identifiers]: Entity
[components]: crate::component::Component

# Similar parameters

`Query` has few sibling [`SystemParam`]s, which perform additional validation:

- [`Single`] - Exactly one matching query item.
- [`Option<Single>`] - Zero or one matching query item.
- [`Populated`] - At least one matching query item.

These parameters will prevent systems from running if their requirements are not met.

[`SystemParam`]: crate::system::system_param::SystemParam
[`Option<Single>`]: Single

# System parameter declaration

A query should always be declared as a system parameter.
This section shows the most common idioms involving the declaration of `Query`.

## Component access

You can fetch an entity's component by specifying a reference to that component in the query's data parameter:

```
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct ComponentA;
#
// A component can be accessed by a shared reference...
fn immutable_query(query: Query<&ComponentA>) {
    // ...
}

// ...or by a mutable reference.
fn mutable_query(query: Query<&mut ComponentA>) {
    // ...
}
#
# bevy_ecs::system::assert_is_system(immutable_query);
# bevy_ecs::system::assert_is_system(mutable_query);
```

Note that components need to be behind a reference (`&` or `&mut`), or the query will not compile:

```compile_fail,E0277
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct ComponentA;
#
// This needs to be `&ComponentA` or `&mut ComponentA` in order to compile.
fn invalid_query(query: Query<ComponentA>) {
    // ...
}
```

## Query filtering

Setting the query filter type parameter will ensure that each query item satisfies the given condition:

```
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct ComponentA;
#
# #[derive(Component)]
# struct ComponentB;
#
// `ComponentA` data will be accessed, but only for entities that also contain `ComponentB`.
fn filtered_query(query: Query<&ComponentA, With<ComponentB>>) {
    // ...
}
#
# bevy_ecs::system::assert_is_system(filtered_query);
```

Note that the filter is `With<ComponentB>`, not `With<&ComponentB>`. Unlike query data, `With`
does not require components to be behind a reference.

## `QueryData` or `QueryFilter` tuples

Using [`tuple`]s, each `Query` type parameter can contain multiple elements.

In the following example two components are accessed simultaneously, and the query items are
filtered on two conditions:

```
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct ComponentA;
#
# #[derive(Component)]
# struct ComponentB;
#
# #[derive(Component)]
# struct ComponentC;
#
# #[derive(Component)]
# struct ComponentD;
#
fn complex_query(
    query: Query<(&mut ComponentA, &ComponentB), (With<ComponentC>, Without<ComponentD>)>
) {
    // ...
}
#
# bevy_ecs::system::assert_is_system(complex_query);
```

Note that this currently only works on tuples with 15 or fewer items. You may nest tuples to
get around this limit:

```
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct ComponentA;
#
# #[derive(Component)]
# struct ComponentB;
#
# #[derive(Component)]
# struct ComponentC;
#
# #[derive(Component)]
# struct ComponentD;
#
fn nested_query(
    query: Query<(&ComponentA, &ComponentB, (&mut ComponentC, &mut ComponentD))>
) {
    // ...
}
#
# bevy_ecs::system::assert_is_system(nested_query);
```

## Entity identifier access

You can access [`Entity`], the entity identifier, by including it in the query data parameter:

```
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct ComponentA;
#
fn entity_id_query(query: Query<(Entity, &ComponentA)>) {
    // ...
}
#
# bevy_ecs::system::assert_is_system(entity_id_query);
```

Be aware that [`Entity`] is not a component, so it does not need to be behind a reference.

## Optional component access

A component can be made optional by wrapping it into an [`Option`]. In the following example, a
query item will still be generated even if the queried entity does not contain `ComponentB`.
When this is the case, `Option<&ComponentB>`'s corresponding value will be `None`.

```
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct ComponentA;
#
# #[derive(Component)]
# struct ComponentB;
#
// Queried items must contain `ComponentA`. If they also contain `ComponentB`, its value will
// be fetched as well.
fn optional_component_query(query: Query<(&ComponentA, Option<&ComponentB>)>) {
    // ...
}
#
# bevy_ecs::system::assert_is_system(optional_component_query);
```

Optional components can hurt performance in some cases, so please read the [performance]
section to learn more about them. Additionally, if you need to declare several optional
components, you may be interested in using [`AnyOf`].

[performance]: #performance
[`AnyOf`]: crate::query::AnyOf

## Disjoint queries

A system cannot contain two queries that break Rust's mutability rules, or else it will panic
when initialized. This can often be fixed with the [`Without`] filter, which makes the queries
disjoint.

In the following example, the two queries can mutably access the same `&mut Health` component
if an entity has both the `Player` and `Enemy` components. Bevy will catch this and panic,
however, instead of breaking Rust's mutability rules:

```should_panic
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct Health;
#
# #[derive(Component)]
# struct Player;
#
# #[derive(Component)]
# struct Enemy;
#
fn randomize_health(
    player_query: Query<&mut Health, With<Player>>,
    enemy_query: Query<&mut Health, With<Enemy>>,
) {
    // ...
}
#
# bevy_ecs::system::assert_system_does_not_conflict(randomize_health);
```

Adding a [`Without`] filter will disjoint the queries. In the following example, any entity
that has both the `Player` and `Enemy` components will be excluded from _both_ queries:

```
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct Health;
#
# #[derive(Component)]
# struct Player;
#
# #[derive(Component)]
# struct Enemy;
#
fn randomize_health(
    player_query: Query<&mut Health, (With<Player>, Without<Enemy>)>,
    enemy_query: Query<&mut Health, (With<Enemy>, Without<Player>)>,
) {
    // ...
}
#
# bevy_ecs::system::assert_system_does_not_conflict(randomize_health);
```

An alternative solution to this problem would be to wrap the conflicting queries in
[`ParamSet`].

[`Without`]: crate::query::Without
[`ParamSet`]: crate::system::ParamSet

## Whole Entity Access

[`EntityRef`] can be used in a query to gain read-only access to all components of an entity.
This is useful when dynamically fetching components instead of baking them into the query type.

```
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct ComponentA;
#
fn all_components_query(query: Query<(EntityRef, &ComponentA)>) {
    // ...
}
#
# bevy_ecs::system::assert_is_system(all_components_query);
```

As [`EntityRef`] can read any component on an entity, a query using it will conflict with *any*
mutable component access.

```should_panic
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct ComponentA;
#
// `EntityRef` provides read access to *all* components on an entity. When combined with
// `&mut ComponentA` in the same query, it creates a conflict because `EntityRef` could read
// `&ComponentA` while `&mut ComponentA` attempts to modify it - violating Rust's borrowing
// rules.
fn invalid_query(query: Query<(EntityRef, &mut ComponentA)>) {
    // ...
}
#
# bevy_ecs::system::assert_system_does_not_conflict(invalid_query);
```

It is strongly advised to couple [`EntityRef`] queries with the use of either [`With`] /
[`Without`] filters or [`ParamSet`]s. Not only does this improve the performance and
parallelization of the system, but it enables systems to gain mutable access to other
components:

```
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct ComponentA;
#
# #[derive(Component)]
# struct ComponentB;
#
// The first query only reads entities that have `ComponentA`, while the second query only
// modifies entities that *don't* have `ComponentA`. Because neither query will access the same
// entity, this system does not conflict.
fn disjoint_query(
    query_a: Query<EntityRef, With<ComponentA>>,
    query_b: Query<&mut ComponentB, Without<ComponentA>>,
) {
    // ...
}
#
# bevy_ecs::system::assert_system_does_not_conflict(disjoint_query);
```

The fundamental rule: [`EntityRef`]'s ability to read all components means it can never
coexist with mutable access. [`With`] / [`Without`] filters can guarantee this by keeping the
queries on completely separate entities.

[`EntityRef`]: crate::world::EntityRef
[`With`]: crate::query::With

# Accessing query items

The following table summarizes the behavior of safe methods that can be used to get query
items:

|Query methods|Effect|
|-|-|
|[`iter`]\[[`_mut`][`iter_mut`]\]|Returns an iterator over all query items.|
|[`iter[_mut]().for_each()`][`for_each`],<br />[`par_iter`]\[[`_mut`][`par_iter_mut`]\]|Runs a specified function for each query item.|
|[`iter_many`]\[[`_unique`][`iter_many_unique`]\]\[[`_mut`][`iter_many_mut`]\]|Iterates over query items that match a list of entities.|
|[`iter_combinations`]\[[`_mut`][`iter_combinations_mut`]\]|Iterates over all combinations of query items.|
|[`single`](Self::single)\[[`_mut`][`single_mut`]\]|Returns a single query item if only one exists.|
|[`get`]\[[`_mut`][`get_mut`]\]|Returns the query item for a specified entity.|
|[`get_many`]\[[`_unique`][`get_many_unique`]\]\[[`_mut`][`get_many_mut`]\]|Returns all query items that match a list of entities.|

There are two methods for each type of query operation: immutable and mutable (ending with `_mut`).
When using immutable methods, the query items returned are of type [`ROQueryItem`], a read-only version of the query item.
In this circumstance, every mutable reference in the query fetch type parameter is substituted by a shared reference.

[`iter`]: Self::iter
[`iter_mut`]: Self::iter_mut
[`for_each`]: #iteratorfor_each
[`par_iter`]: Self::par_iter
[`par_iter_mut`]: Self::par_iter_mut
[`iter_many`]: Self::iter_many
[`iter_many_unique`]: Self::iter_many_unique
[`iter_many_mut`]: Self::iter_many_mut
[`iter_combinations`]: Self::iter_combinations
[`iter_combinations_mut`]: Self::iter_combinations_mut
[`single_mut`]: Self::single_mut
[`get`]: Self::get
[`get_mut`]: Self::get_mut
[`get_many`]: Self::get_many
[`get_many_unique`]: Self::get_many_unique
[`get_many_mut`]: Self::get_many_mut

# Performance

Creating a `Query` is a low-cost constant operation. Iterating it, on the other hand, fetches
data from the world and generates items, which can have a significant computational cost.

Two systems cannot be executed in parallel if both access the same component type where at
least one of the accesses is mutable. Because of this, it is recommended for queries to only
fetch mutable access to components when necessary, since immutable access can be parallelized.

Query filters ([`With`] / [`Without`]) can improve performance because they narrow the kinds of
entities that can be fetched. Systems that access fewer kinds of entities are more likely to be
parallelized by the scheduler.

On the other hand, be careful using optional components (`Option<&ComponentA>`) and
[`EntityRef`] because they broaden the amount of entities kinds that can be accessed. This is
especially true of a query that _only_ fetches optional components or [`EntityRef`], as the
query would iterate over all entities in the world.

There are two types of [component storage types]: [`Table`] and [`SparseSet`]. [`Table`] offers
fast iteration speeds, but slower insertion and removal speeds. [`SparseSet`] is the opposite:
it offers fast component insertion and removal speeds, but slower iteration speeds.

The following table compares the computational complexity of the various methods and
operations, where:

- **n** is the number of entities that match the query.
- **r** is the number of elements in a combination.
- **k** is the number of involved entities in the operation.
- **a** is the number of archetypes in the world.
- **C** is the [binomial coefficient], used to count combinations. <sub>n</sub>C<sub>r</sub> is
  read as "*n* choose *r*" and is equivalent to the number of distinct unordered subsets of *r*
  elements that can be taken from a set of *n* elements.

|Query operation|Computational complexity|
|-|-|
|[`iter`]\[[`_mut`][`iter_mut`]\]|O(n)|
|[`iter[_mut]().for_each()`][`for_each`],<br/>[`par_iter`]\[[`_mut`][`par_iter_mut`]\]|O(n)|
|[`iter_many`]\[[`_mut`][`iter_many_mut`]\]|O(k)|
|[`iter_combinations`]\[[`_mut`][`iter_combinations_mut`]\]|O(<sub>n</sub>C<sub>r</sub>)|
|[`single`](Self::single)\[[`_mut`][`single_mut`]\]|O(a)|
|[`get`]\[[`_mut`][`get_mut`]\]|O(1)|
|[`get_many`]|O(k)|
|[`get_many_mut`]|O(k<sup>2</sup>)|
|Archetype-based filtering ([`With`], [`Without`], [`Or`])|O(a)|
|Change detection filtering ([`Added`], [`Changed`], [`Spawned`])|O(a + n)|

[component storage types]: crate::component::StorageType
[`Table`]: crate::storage::Table
[`SparseSet`]: crate::storage::SparseSet
[binomial coefficient]: https://en.wikipedia.org/wiki/Binomial_coefficient
[`Or`]: crate::query::Or
[`Added`]: crate::query::Added
[`Changed`]: crate::query::Changed
[`Spawned`]: crate::query::Spawned

# `Iterator::for_each`

The `for_each` methods appear to be generally faster than `for`-loops when run on worlds with
high archetype fragmentation, and may enable additional optimizations like [autovectorization]. It
is strongly advised to only use [`Iterator::for_each`] if it tangibly improves performance.
*Always* profile or benchmark before and after the change!

```rust
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct ComponentA;
#
fn system(query: Query<&ComponentA>) {
    // This may result in better performance...
    query.iter().for_each(|component| {
        // ...
    });

    // ...than this. Always benchmark to validate the difference!
    for component in query.iter() {
        // ...
    }
}
#
# bevy_ecs::system::assert_is_system(system);
```

[autovectorization]: https://en.wikipedia.org/wiki/Automatic_vectorization

**Generic Parameters:**
- 'world
- 'state
- D
- F

**Methods:**

- `fn as_readonly(self: &Self) -> Query<'s, <D as >::ReadOnly, F>` - Returns another `Query` from this that fetches the read-only version of the query items.
- `fn into_readonly(self: Self) -> Query<'w, 's, <D as >::ReadOnly, F>` - Returns another `Query` from this that fetches the read-only version of the query items.
- `fn reborrow(self: & mut Self) -> Query<'s, D, F>` - Returns a new `Query` reborrowing the access from this one. The current query will be unusable
- `fn reborrow_unsafe(self: &Self) -> Query<'s, D, F>` - Returns a new `Query` reborrowing the access from this one.
- `fn iter(self: &Self) -> QueryIter<'s, <D as >::ReadOnly, F>` - Returns an [`Iterator`] over the read-only query items.
- `fn iter_mut(self: & mut Self) -> QueryIter<'s, D, F>` - Returns an [`Iterator`] over the query items.
- `fn iter_inner(self: Self) -> QueryIter<'w, 's, D, F>` - Returns an [`Iterator`] over the query items, with the actual "inner" world lifetime.
- `fn iter_combinations<const K>(self: &Self) -> QueryCombinationIter<'s, <D as >::ReadOnly, F, K>` - Returns a [`QueryCombinationIter`] over all combinations of `K` read-only query items without repetition.
- `fn iter_combinations_mut<const K>(self: & mut Self) -> QueryCombinationIter<'s, D, F, K>` - Returns a [`QueryCombinationIter`] over all combinations of `K` query items without repetition.
- `fn iter_combinations_inner<const K>(self: Self) -> QueryCombinationIter<'w, 's, D, F, K>` - Returns a [`QueryCombinationIter`] over all combinations of `K` query items without repetition.
- `fn iter_many<EntityList>(self: &Self, entities: EntityList) -> QueryManyIter<'s, <D as >::ReadOnly, F, <EntityList as >::IntoIter>` - Returns an [`Iterator`] over the read-only query items generated from an [`Entity`] list.
- `fn iter_many_mut<EntityList>(self: & mut Self, entities: EntityList) -> QueryManyIter<'s, D, F, <EntityList as >::IntoIter>` - Returns an iterator over the query items generated from an [`Entity`] list.
- `fn iter_many_inner<EntityList>(self: Self, entities: EntityList) -> QueryManyIter<'w, 's, D, F, <EntityList as >::IntoIter>` - Returns an iterator over the query items generated from an [`Entity`] list.
- `fn iter_many_unique<EntityList>(self: &Self, entities: EntityList) -> QueryManyUniqueIter<'s, <D as >::ReadOnly, F, <EntityList as >::IntoIter>` - Returns an [`Iterator`] over the unique read-only query items generated from an [`EntitySet`].
- `fn iter_many_unique_mut<EntityList>(self: & mut Self, entities: EntityList) -> QueryManyUniqueIter<'s, D, F, <EntityList as >::IntoIter>` - Returns an iterator over the unique query items generated from an [`EntitySet`].
- `fn iter_many_unique_inner<EntityList>(self: Self, entities: EntityList) -> QueryManyUniqueIter<'w, 's, D, F, <EntityList as >::IntoIter>` - Returns an iterator over the unique query items generated from an [`EntitySet`].
- `fn iter_unsafe(self: &Self) -> QueryIter<'s, D, F>` - Returns an [`Iterator`] over the query items.
- `fn iter_combinations_unsafe<const K>(self: &Self) -> QueryCombinationIter<'s, D, F, K>` - Iterates over all possible combinations of `K` query items without repetition.
- `fn iter_many_unsafe<EntityList>(self: &Self, entities: EntityList) -> QueryManyIter<'s, D, F, <EntityList as >::IntoIter>` - Returns an [`Iterator`] over the query items generated from an [`Entity`] list.
- `fn iter_many_unique_unsafe<EntityList>(self: &Self, entities: EntityList) -> QueryManyUniqueIter<'s, D, F, <EntityList as >::IntoIter>` - Returns an [`Iterator`] over the unique query items generated from an [`Entity`] list.
- `fn par_iter(self: &Self) -> QueryParIter<'s, <D as >::ReadOnly, F>` - Returns a parallel iterator over the query results for the given [`World`].
- `fn par_iter_mut(self: & mut Self) -> QueryParIter<'s, D, F>` - Returns a parallel iterator over the query results for the given [`World`].
- `fn par_iter_inner(self: Self) -> QueryParIter<'w, 's, D, F>` - Returns a parallel iterator over the query results for the given [`World`](crate::world::World).
- `fn par_iter_many<EntityList>(self: &Self, entities: EntityList) -> QueryParManyIter<'s, <D as >::ReadOnly, F, <EntityList as >::Item>` - Returns a parallel iterator over the read-only query items generated from an [`Entity`] list.
- `fn par_iter_many_unique<EntityList>(self: &Self, entities: EntityList) -> QueryParManyUniqueIter<'s, <D as >::ReadOnly, F, <EntityList as >::Item>` - Returns a parallel iterator over the unique read-only query items generated from an [`EntitySet`].
- `fn par_iter_many_unique_mut<EntityList>(self: & mut Self, entities: EntityList) -> QueryParManyUniqueIter<'s, D, F, <EntityList as >::Item>` - Returns a parallel iterator over the unique query items generated from an [`EntitySet`].
- `fn contiguous_iter(self: &Self) -> Result<QueryContiguousIter<'s, <D as >::ReadOnly, F>, QueryNotDenseError>` - Returns a contiguous iterator over the query results for the given
- `fn contiguous_iter_mut(self: & mut Self) -> Result<QueryContiguousIter<'s, D, F>, QueryNotDenseError>` - Returns a mutable contiguous iterator over the query results for the given
- `fn contiguous_iter_inner(self: Self) -> Result<QueryContiguousIter<'w, 's, D, F>, QueryNotDenseError>` - Returns a contiguous iterator over the query results for the given
- `fn contiguous_par_iter(self: &Self) -> Result<QueryContiguousParIter<'s, <D as >::ReadOnly, F>, QueryNotDenseError>` - Returns a parallel iterator over contiguous query results for the given
- `fn contiguous_par_iter_mut(self: & mut Self) -> Result<QueryContiguousParIter<'s, D, F>, QueryNotDenseError>` - Returns a parallel iterator over contiguous query results for the given
- `fn contiguous_par_iter_inner(self: Self) -> Result<QueryContiguousParIter<'w, 's, D, F>, QueryNotDenseError>` - Returns a parallel iterator over contiguous query results for the given
- `fn get(self: &Self, entity: Entity) -> Result<ROQueryItem<'s, D>, QueryEntityError>` - Returns the read-only query item for the given [`Entity`].
- `fn get_many<const N>(self: &Self, entities: [Entity; N]) -> Result<[ROQueryItem<'s, D>; N], QueryEntityError>` - Returns the read-only query items for the given array of [`Entity`].
- `fn get_many_unique<const N>(self: &Self, entities: UniqueEntityArray<N>) -> Result<[ROQueryItem<'s, D>; N], QueryEntityError>` - Returns the read-only query items for the given [`UniqueEntityArray`].
- `fn get_mut(self: & mut Self, entity: Entity) -> Result<<D as >::Item, QueryEntityError>` - Returns the query item for the given [`Entity`].
- `fn get_inner(self: Self, entity: Entity) -> Result<<D as >::Item, QueryEntityError>` - Returns the query item for the given [`Entity`].
- `fn get_many_mut<const N>(self: & mut Self, entities: [Entity; N]) -> Result<[<D as >::Item; N], QueryEntityError>` - Returns the query items for the given array of [`Entity`].
- `fn get_many_unique_mut<const N>(self: & mut Self, entities: UniqueEntityArray<N>) -> Result<[<D as >::Item; N], QueryEntityError>` - Returns the query items for the given [`UniqueEntityArray`].
- `fn get_many_mut_inner<const N>(self: Self, entities: [Entity; N]) -> Result<[<D as >::Item; N], QueryEntityError>` - Returns the query items for the given array of [`Entity`].
- `fn get_many_inner<const N>(self: Self, entities: [Entity; N]) -> Result<[<D as >::Item; N], QueryEntityError>` - Returns the query items for the given array of [`Entity`].
- `fn get_many_unique_inner<const N>(self: Self, entities: UniqueEntityArray<N>) -> Result<[<D as >::Item; N], QueryEntityError>` - Returns the query items for the given [`UniqueEntityArray`].
- `fn get_unchecked(self: &Self, entity: Entity) -> Result<<D as >::Item, QueryEntityError>` - Returns the query item for the given [`Entity`].
- `fn single(self: &Self) -> Result<ROQueryItem<'s, D>, QuerySingleError>` - Returns a single read-only query item when there is exactly one entity matching the query.
- `fn single_mut(self: & mut Self) -> Result<<D as >::Item, QuerySingleError>` - Returns a single query item when there is exactly one entity matching the query.
- `fn single_inner(self: Self) -> Result<<D as >::Item, QuerySingleError>` - Returns a single query item when there is exactly one entity matching the query.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if there are no query items.
- `fn contains(self: &Self, entity: Entity) -> bool` - Returns `true` if the given [`Entity`] matches the query.
- `fn count(self: &Self) -> usize` - Counts the number of entities that match the query.
- `fn transmute_lens<NewD>(self: & mut Self) -> QueryLens<NewD>` - Returns a [`QueryLens`] that can be used to construct a new [`Query`] giving more
- `fn transmute_lens_inner<NewD>(self: Self) -> QueryLens<'w, NewD>` - Returns a [`QueryLens`] that can be used to construct a new `Query` giving more restrictive
- `fn transmute_lens_filtered<NewD, NewF>(self: & mut Self) -> QueryLens<NewD, NewF>` - Equivalent to [`Self::transmute_lens`] but also includes a [`QueryFilter`] type.
- `fn transmute_lens_filtered_inner<NewD, NewF>(self: Self) -> QueryLens<'w, NewD, NewF>` - Equivalent to [`Self::transmute_lens_inner`] but also includes a [`QueryFilter`] type.
- `fn as_query_lens(self: & mut Self) -> QueryLens<D>` - Gets a [`QueryLens`] with the same accesses as the existing query
- `fn into_query_lens(self: Self) -> QueryLens<'w, D>` - Gets a [`QueryLens`] with the same accesses as the existing query
- `fn join<'a, OtherD, NewD>(self: &'a  mut Self, other: &'a  mut Query<OtherD>) -> QueryLens<'a, NewD>` - Returns a [`QueryLens`] that can be used to get a query with the combined fetch.
- `fn join_inner<OtherD, NewD>(self: Self, other: Query<'w, OtherD>) -> QueryLens<'w, NewD>` - Returns a [`QueryLens`] that can be used to get a query with the combined fetch.
- `fn join_filtered<'a, OtherD, OtherF, NewD, NewF>(self: &'a  mut Self, other: &'a  mut Query<OtherD, OtherF>) -> QueryLens<'a, NewD, NewF>` - Equivalent to [`Self::join`] but also includes a [`QueryFilter`] type.
- `fn join_filtered_inner<OtherD, OtherF, NewD, NewF>(self: Self, other: Query<'w, OtherD, OtherF>) -> QueryLens<'w, NewD, NewF>` - Equivalent to [`Self::join_inner`] but also includes a [`QueryFilter`] type.
- `fn related<R>(self: &'w Self, entity: Entity) -> Option<Entity>` - If the given `entity` contains the `R` [`Relationship`] component, returns the
- `fn relationship_sources<S>(self: &'w Self, entity: Entity) -> impl Trait` - If the given `entity` contains the `S` [`RelationshipTarget`] component, returns the
- `fn root_ancestor<R>(self: &'w Self, entity: Entity) -> Entity` - Recursively walks up the tree defined by the given `R` [`Relationship`] until
- `fn iter_leaves<S>(self: &'w Self, entity: Entity) -> impl Trait` - Iterates all "leaf entities" as defined by the [`RelationshipTarget`] hierarchy.
- `fn iter_siblings<R>(self: &'w Self, entity: Entity) -> impl Trait` - Iterates all sibling entities that also have the `R` [`Relationship`] with the same target entity.
- `fn iter_descendants<S>(self: &'w Self, entity: Entity) -> DescendantIter<'w, 's, D, F, S>` - Iterates all descendant entities as defined by the given `entity`'s [`RelationshipTarget`] and their recursive
- `fn iter_descendants_depth_first<S>(self: &'w Self, entity: Entity) -> DescendantDepthFirstIter<'w, 's, D, F, S>` - Iterates all descendant entities as defined by the given `entity`'s [`RelationshipTarget`] and their recursive
- `fn iter_ancestors<R>(self: &'w Self, entity: Entity) -> AncestorIter<'w, 's, D, F, R>` - Iterates all ancestors of the given `entity` as defined by the `R` [`Relationship`].

**Traits:** ReadOnlySystemParam, Copy

**Trait Implementations:**

- **From**
  - `fn from(value: &'s  mut QueryLens<'w, Q, F>) -> Query<'s, 's, Q, F>`
- **SystemParam**
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut SystemMeta, system_access: & mut SystemAccess, world: & mut World)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, system_meta: &SystemMeta, world: UnsafeWorldCell<'w>, change_tick: Tick) -> Result<<Self as >::Item, SystemParamValidationError>`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



## bevy_ecs::system::query::QueryLens

*Struct*

Type returned from [`Query::transmute_lens`] containing the new [`QueryState`].

Call [`query`](QueryLens::query) or [`into`](Into::into) to construct the resulting [`Query`]

**Generic Parameters:**
- 'w
- Q
- F

**Methods:**

- `fn query_inner(self: &Self) -> Query<'w, Q, F>` - Create a [`Query`] from the underlying [`QueryState`].
- `fn query(self: & mut Self) -> Query<Q, F>` - Create a [`Query`] from the underlying [`QueryState`].

**Trait Implementations:**

- **From**
  - `fn from(value: &'q  mut Query<'w, Q, F>) -> QueryLens<'q, Q, F>`



## bevy_ecs::system::query::Single

*Struct*

[System parameter] that provides access to single entity's components, much like [`Query::single`]/[`Query::single_mut`].

This [`SystemParam`](crate::system::SystemParam) fails validation if zero or more than one matching entity exists.
This will cause the system to be skipped, according to the rules laid out in [`SystemParamValidationError`](crate::system::SystemParamValidationError).

Use [`Option<Single<D, F>>`] instead if zero or one matching entities can exist.

Note that [`Single`] is not used as a search optimization. It is used as a validation with slight overhead compared to [`Query`].

See [`Query`] for more details.

[System parameter]: crate::system::SystemParam

# Example
```
# use bevy_ecs::prelude::*;
#[derive(Component)]
struct Hiding;

#[derive(Component)]
struct Boss {
   health: f32
};

#[derive(Component)]
struct EnemySize {
   height: f32
};

fn hurt_boss(mut boss: Single<&mut Boss, Without<Hiding>>) {
   boss.health -= 4.0;
}

fn hurt_and_shrink_boss(mut boss_and_size: Single<(&mut Boss, &mut EnemySize)>) {
   let (mut boss, mut size) = boss_and_size.into_inner();
   boss.health -= 4.0;
   size.height *= 0.5;
}
```
Note that because [`Single`] implements [`Deref`] and [`DerefMut`], methods and fields like `health` can be accessed directly.
You can also access the underlying data manually, by calling `.deref`/`.deref_mut`, or by using the `*` operator.
When mutable elements appear in [`Single`], use `.into_inner` to extract the tuple elements to mutate them.

**Generic Parameters:**
- 'w
- 's
- D
- F

**Methods:**

- `fn into_inner(self: Self) -> <D as >::Item` - Returns the inner item with ownership.

**Traits:** ReadOnlySystemParam

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **SystemParam**
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut SystemMeta, system_access: & mut SystemAccess, world: & mut World)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, system_meta: &SystemMeta, world: UnsafeWorldCell<'w>, change_tick: Tick) -> Result<<Self as >::Item, SystemParamValidationError>`



