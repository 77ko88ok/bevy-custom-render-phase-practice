**bevy_ecs > system > query > Query**

# Module: system::query::Query

## Contents

**Functions**

- [`as_query_lens`](#as_query_lens) - Gets a [`QueryLens`] with the same accesses as the existing query
- [`as_readonly`](#as_readonly) - Returns another `Query` from this that fetches the read-only version of the query items.
- [`contiguous_iter`](#contiguous_iter) - Returns a contiguous iterator over the query results for the given
- [`contiguous_iter_mut`](#contiguous_iter_mut) - Returns a mutable contiguous iterator over the query results for the given
- [`contiguous_par_iter`](#contiguous_par_iter) - Returns a parallel iterator over contiguous query results for the given
- [`contiguous_par_iter_mut`](#contiguous_par_iter_mut) - Returns a parallel iterator over contiguous query results for the given
- [`get`](#get) - Returns the read-only query item for the given [`Entity`].
- [`get_many`](#get_many) - Returns the read-only query items for the given array of [`Entity`].
- [`get_many_mut`](#get_many_mut) - Returns the query items for the given array of [`Entity`].
- [`get_many_mut_inner`](#get_many_mut_inner) - Returns the query items for the given array of [`Entity`].
- [`get_many_unique`](#get_many_unique) - Returns the read-only query items for the given [`UniqueEntityArray`].
- [`get_many_unique_mut`](#get_many_unique_mut) - Returns the query items for the given [`UniqueEntityArray`].
- [`get_mut`](#get_mut) - Returns the query item for the given [`Entity`].
- [`into_readonly`](#into_readonly) - Returns another `Query` from this that fetches the read-only version of the query items.
- [`is_empty`](#is_empty) - Returns `true` if there are no query items.
- [`iter`](#iter) - Returns an [`Iterator`] over the read-only query items.
- [`iter_combinations`](#iter_combinations) - Returns a [`QueryCombinationIter`] over all combinations of `K` read-only query items without repetition.
- [`iter_combinations_inner`](#iter_combinations_inner) - Returns a [`QueryCombinationIter`] over all combinations of `K` query items without repetition.
- [`iter_combinations_mut`](#iter_combinations_mut) - Returns a [`QueryCombinationIter`] over all combinations of `K` query items without repetition.
- [`iter_inner`](#iter_inner) - Returns an [`Iterator`] over the query items, with the actual "inner" world lifetime.
- [`iter_many`](#iter_many) - Returns an [`Iterator`] over the read-only query items generated from an [`Entity`] list.
- [`iter_many_inner`](#iter_many_inner) - Returns an iterator over the query items generated from an [`Entity`] list.
- [`iter_many_mut`](#iter_many_mut) - Returns an iterator over the query items generated from an [`Entity`] list.
- [`iter_many_unique`](#iter_many_unique) - Returns an [`Iterator`] over the unique read-only query items generated from an [`EntitySet`].
- [`iter_many_unique_inner`](#iter_many_unique_inner) - Returns an iterator over the unique query items generated from an [`EntitySet`].
- [`iter_many_unique_mut`](#iter_many_unique_mut) - Returns an iterator over the unique query items generated from an [`EntitySet`].
- [`iter_mut`](#iter_mut) - Returns an [`Iterator`] over the query items.
- [`join`](#join) - Returns a [`QueryLens`] that can be used to get a query with the combined fetch.
- [`join_filtered`](#join_filtered) - Equivalent to [`Self::join`] but also includes a [`QueryFilter`] type.
- [`join_inner`](#join_inner) - Returns a [`QueryLens`] that can be used to get a query with the combined fetch.
- [`par_iter`](#par_iter) - Returns a parallel iterator over the query results for the given [`World`].
- [`par_iter_many`](#par_iter_many) - Returns a parallel iterator over the read-only query items generated from an [`Entity`] list.
- [`par_iter_many_unique`](#par_iter_many_unique) - Returns a parallel iterator over the unique read-only query items generated from an [`EntitySet`].
- [`par_iter_many_unique_mut`](#par_iter_many_unique_mut) - Returns a parallel iterator over the unique query items generated from an [`EntitySet`].
- [`par_iter_mut`](#par_iter_mut) - Returns a parallel iterator over the query results for the given [`World`].
- [`reborrow`](#reborrow) - Returns a new `Query` reborrowing the access from this one. The current query will be unusable
- [`single`](#single) - Returns a single read-only query item when there is exactly one entity matching the query.
- [`single_mut`](#single_mut) - Returns a single query item when there is exactly one entity matching the query.
- [`transmute_lens`](#transmute_lens) - Returns a [`QueryLens`] that can be used to construct a new [`Query`] giving more
- [`transmute_lens_filtered`](#transmute_lens_filtered) - Equivalent to [`Self::transmute_lens`] but also includes a [`QueryFilter`] type.
- [`transmute_lens_inner`](#transmute_lens_inner) - Returns a [`QueryLens`] that can be used to construct a new `Query` giving more restrictive

---

## bevy_ecs::system::query::Query::as_query_lens

*Function*

Gets a [`QueryLens`] with the same accesses as the existing query

```rust
fn as_query_lens(self: & mut Self) -> QueryLens<D>
```



## bevy_ecs::system::query::Query::as_readonly

*Function*

Returns another `Query` from this that fetches the read-only version of the query items.

For example, `Query<(&mut D1, &D2, &mut D3), With<F>>` will become `Query<(&D1, &D2, &D3), With<F>>`.
This can be useful when working around the borrow checker,
or reusing functionality between systems via functions that accept query types.

# See also

[`into_readonly`](Self::into_readonly) for a version that consumes the `Query` to return one with the full `'world` lifetime.

```rust
fn as_readonly(self: &Self) -> Query<'s, <D as >::ReadOnly, F>
```



## bevy_ecs::system::query::Query::contiguous_iter

*Function*

Returns a contiguous iterator over the query results for the given
[`World`](crate::world::World) or [`Err`] with [`QueryNotDenseError`] if the query is not dense hence not contiguously
iterable.

Contiguous iteration enables getting slices of contiguously lying components (which lie in the same table), which for example
may be used for simd-operations, which may accelerate an algorithm.

# Example

The following system despawns all entities which health is negative.

```
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct Health(pub f32);

fn despawn_all_dead_entities(mut commands: Commands, query: Query<(Entity, &Health)>) {
    for (entities, health) in query.contiguous_iter().unwrap() {
        // For each entity there is one component, hence it always holds true
        assert!(entities.len() == health.len());
        for (entity, health) in entities.iter().zip(health.iter()) {
            if health.0 < 0.0 {
                commands.entity(*entity).despawn();
            }
        }
    }
}

```

A mutable version: [`Self::contiguous_iter_mut`]

```rust
fn contiguous_iter(self: &Self) -> Result<QueryContiguousIter<'s, <D as >::ReadOnly, F>, QueryNotDenseError>
```



## bevy_ecs::system::query::Query::contiguous_iter_mut

*Function*

Returns a mutable contiguous iterator over the query results for the given
[`World`](crate::world::World) or [`Err`] with [`QueryNotDenseError`] if the query is not dense hence not contiguously
iterable.

Contiguous iteration enables getting slices of contiguously lying components (which lie in the same table), which for example
may be used for simd-operations, which may accelerate an algorithm.

# Example

The following system applies a "health decay" effect on all entities, which reduces their
health by some fraction.

```
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct Health(pub f32);
#
# #[derive(Component)]
# struct HealthDecay(pub f32);

fn apply_health_decay(mut query: Query<(&mut Health, &HealthDecay)>) {
    for (mut health, decay) in query.contiguous_iter_mut().unwrap() {
        // all data slices returned by component queries are the same size
        assert!(health.len() == decay.len());
        // we could have used health.bypass_change_detection() to do less work.
        for (health, decay) in health.iter_mut().zip(decay) {
            health.0 *= decay.0;
        }
    }
}
```
An immutable version: [`Self::contiguous_iter`]

```rust
fn contiguous_iter_mut(self: & mut Self) -> Result<QueryContiguousIter<'s, D, F>, QueryNotDenseError>
```



## bevy_ecs::system::query::Query::contiguous_par_iter

*Function*

Returns a parallel iterator over contiguous query results for the given
[`World`].

Contiguous iteration enables getting slices of contiguously laid out
components that reside in the same table. These slices may for example
be used for SIMD operations.

This parallel iterator is always guaranteed to return results from each
matching entity once and only once. Iteration order and thread
assignment is not guaranteed.

If the query isn't contiguously iterable because it isn't dense, this
method returns a [`QueryNotDenseError`].

If the `multithreaded` feature is disabled, iterating with this operates
identically to [`Iterator::for_each`] on [`QueryContiguousIter`].

This can only be called for read-only queries. For queries that may
write to the components they query, see [`Self::par_iter_mut`].

Note that you must use the `for_each` method to iterate over the
results. See [`Self::contiguous_par_iter_mut`] for an example.

[`World`]: crate::world::World

```rust
fn contiguous_par_iter(self: &Self) -> Result<QueryContiguousParIter<'s, <D as >::ReadOnly, F>, QueryNotDenseError>
```



## bevy_ecs::system::query::Query::contiguous_par_iter_mut

*Function*

Returns a parallel iterator over contiguous query results for the given
[`World`].

Contiguous iteration enables getting slices of contiguously laid out
components that reside in the same table. These slices may for example
be used for SIMD operations.

This parallel contiguous iterator is always guaranteed to return results
from each matching entity once and only once. Iteration order and thread
assignment is not guaranteed.

If the `multithreaded` feature is disabled, iterating with this operates
identically to [`Iterator::for_each`] on [`QueryContiguousIter`].

This can only be called for mutable queries. See [`par_iter`] for
read-only queries.

# Example

Here, the `gravity_system` updates the `Velocity` component of every entity that contains it:

```
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct Velocity { x: f32, y: f32, z: f32 }
fn gravity_system(mut query: Query<&mut Velocity>) {
    const DELTA: f32 = 1.0 / 60.0;
    query.contiguous_par_iter_mut().unwrap().for_each(|mut velocities| {
        for mut velocity in velocities {
            velocity.y -= 9.8 * DELTA;
        }
    });
}
# bevy_ecs::system::assert_is_system(gravity_system);
```

[`par_iter`]: Self::par_iter
[`World`]: crate::world::World

```rust
fn contiguous_par_iter_mut(self: & mut Self) -> Result<QueryContiguousParIter<'s, D, F>, QueryNotDenseError>
```



## bevy_ecs::system::query::Query::get

*Function*

Returns the read-only query item for the given [`Entity`].

In case of a nonexisting entity or mismatched component, a [`QueryEntityError`] is returned instead.

This is always guaranteed to run in `O(1)` time.

# Example

Here, `get` is used to retrieve the exact query item of the entity specified by the `SelectedCharacter` resource.

```
# use bevy_ecs::prelude::*;
#
# #[derive(Resource)]
# struct SelectedCharacter { entity: Entity }
# #[derive(Component)]
# struct Character { name: String }
#
fn print_selected_character_name_system(
       query: Query<&Character>,
       selection: Res<SelectedCharacter>
)
{
    if let Ok(selected_character) = query.get(selection.entity) {
        println!("{}", selected_character.name);
    }
}
# bevy_ecs::system::assert_is_system(print_selected_character_name_system);
```

# See also

- [`get_mut`](Self::get_mut) to get a mutable query item.

```rust
fn get(self: &Self, entity: Entity) -> Result<ROQueryItem<'s, D>, QueryEntityError>
```



## bevy_ecs::system::query::Query::get_many

*Function*

Returns the read-only query items for the given array of [`Entity`].

The returned query items are in the same order as the input.
In case of a nonexisting entity or mismatched component, a [`QueryEntityError`] is returned instead.
The elements of the array do not need to be unique, unlike `get_many_mut`.

# Examples

```
use bevy_ecs::prelude::*;
use bevy_ecs::query::QueryEntityError;

#[derive(Component, PartialEq, Debug)]
struct A(usize);

let mut world = World::new();
let entity_vec: Vec<Entity> = (0..3).map(|i| world.spawn(A(i)).id()).collect();
let entities: [Entity; 3] = entity_vec.try_into().unwrap();

world.spawn(A(73));

let mut query_state = world.query::<&A>();
let query = query_state.query(&world);

let component_values = query.get_many(entities).unwrap();

assert_eq!(component_values, [&A(0), &A(1), &A(2)]);

let wrong_entity = Entity::from_raw_u32(365).unwrap();

assert_eq!(
    match query.get_many([wrong_entity]).unwrap_err() {
        QueryEntityError::NotSpawned(error) => error.entity(),
        _ => panic!(),
    },
    wrong_entity
);
```

# See also

- [`get_many_mut`](Self::get_many_mut) to get mutable query items.
- [`get_many_unique`](Self::get_many_unique) to only handle unique inputs.

```rust
fn get_many<const N>(self: &Self, entities: [Entity; N]) -> Result<[ROQueryItem<'s, D>; N], QueryEntityError>
```



## bevy_ecs::system::query::Query::get_many_mut

*Function*

Returns the query items for the given array of [`Entity`].

The returned query items are in the same order as the input.
In case of a nonexisting entity, duplicate entities or mismatched component, a [`QueryEntityError`] is returned instead.

# Examples

```
use bevy_ecs::prelude::*;
use bevy_ecs::query::QueryEntityError;

#[derive(Component, PartialEq, Debug)]
struct A(usize);

let mut world = World::new();

let entities: Vec<Entity> = (0..3).map(|i| world.spawn(A(i)).id()).collect();
let entities: [Entity; 3] = entities.try_into().unwrap();

world.spawn(A(73));
let wrong_entity = Entity::from_raw_u32(57).unwrap();
let invalid_entity = world.spawn_empty().id();


let mut query_state = world.query::<&mut A>();
let mut query = query_state.query_mut(&mut world);

let mut mutable_component_values = query.get_many_mut(entities).unwrap();

for mut a in &mut mutable_component_values {
    a.0 += 5;
}

let component_values = query.get_many(entities).unwrap();

assert_eq!(component_values, [&A(5), &A(6), &A(7)]);

assert_eq!(
    match query
        .get_many_mut([wrong_entity])
        .unwrap_err()
    {
        QueryEntityError::NotSpawned(error) => error.entity(),
        _ => panic!(),
    },
    wrong_entity
);
assert_eq!(
    match query
        .get_many_mut([invalid_entity])
        .unwrap_err()
    {
        QueryEntityError::QueryDoesNotMatch(entity, _) => entity,
        _ => panic!(),
    },
    invalid_entity
);
assert_eq!(
    query
        .get_many_mut([entities[0], entities[0]])
        .unwrap_err(),
    QueryEntityError::AliasedMutability(entities[0])
);
```
# See also

- [`get_many`](Self::get_many) to get read-only query items without checking for duplicate entities.

```rust
fn get_many_mut<const N>(self: & mut Self, entities: [Entity; N]) -> Result<[<D as >::Item; N], QueryEntityError>
```



## bevy_ecs::system::query::Query::get_many_mut_inner

*Function*

Returns the query items for the given array of [`Entity`].
This consumes the [`Query`] to return results with the actual "inner" world lifetime.

The returned query items are in the same order as the input.
In case of a nonexisting entity, duplicate entities or mismatched component, a [`QueryEntityError`] is returned instead.

# See also

- [`get_many`](Self::get_many) to get read-only query items without checking for duplicate entities.
- [`get_many_mut`](Self::get_many_mut) to get items using a mutable reference.
- [`get_many_inner`](Self::get_many_mut_inner) to get read-only query items with the actual "inner" world lifetime.

```rust
fn get_many_mut_inner<const N>(self: Self, entities: [Entity; N]) -> Result<[<D as >::Item; N], QueryEntityError>
```



## bevy_ecs::system::query::Query::get_many_unique

*Function*

Returns the read-only query items for the given [`UniqueEntityArray`].

The returned query items are in the same order as the input.
In case of a nonexisting entity or mismatched component, a [`QueryEntityError`] is returned instead.

# Examples

```
use bevy_ecs::{prelude::*, query::QueryEntityError, entity::{EntitySetIterator, UniqueEntityArray, UniqueEntityVec}};

#[derive(Component, PartialEq, Debug)]
struct A(usize);

let mut world = World::new();
let entity_set: UniqueEntityVec = world.spawn_batch((0..3).map(A)).collect_set();
let entity_set: UniqueEntityArray<3> = entity_set.try_into().unwrap();

world.spawn(A(73));

let mut query_state = world.query::<&A>();
let query = query_state.query(&world);

let component_values = query.get_many_unique(entity_set).unwrap();

assert_eq!(component_values, [&A(0), &A(1), &A(2)]);

let wrong_entity = Entity::from_raw_u32(365).unwrap();

assert_eq!(
    match query.get_many_unique(UniqueEntityArray::from([wrong_entity])).unwrap_err() {
        QueryEntityError::NotSpawned(error) => error.entity(),
        _ => panic!(),
    },
    wrong_entity
);
```

# See also

- [`get_many_unique_mut`](Self::get_many_mut) to get mutable query items.
- [`get_many`](Self::get_many) to handle inputs with duplicates.

```rust
fn get_many_unique<const N>(self: &Self, entities: UniqueEntityArray<N>) -> Result<[ROQueryItem<'s, D>; N], QueryEntityError>
```



## bevy_ecs::system::query::Query::get_many_unique_mut

*Function*

Returns the query items for the given [`UniqueEntityArray`].

The returned query items are in the same order as the input.
In case of a nonexisting entity or mismatched component, a [`QueryEntityError`] is returned instead.

# Examples

```
use bevy_ecs::{prelude::*, query::QueryEntityError, entity::{EntitySetIterator, UniqueEntityArray, UniqueEntityVec}};

#[derive(Component, PartialEq, Debug)]
struct A(usize);

let mut world = World::new();

let entity_set: UniqueEntityVec = world.spawn_batch((0..3).map(A)).collect_set();
let entity_set: UniqueEntityArray<3> = entity_set.try_into().unwrap();

world.spawn(A(73));
let wrong_entity = Entity::from_raw_u32(57).unwrap();
let invalid_entity = world.spawn_empty().id();


let mut query_state = world.query::<&mut A>();
let mut query = query_state.query_mut(&mut world);

let mut mutable_component_values = query.get_many_unique_mut(entity_set).unwrap();

for mut a in &mut mutable_component_values {
    a.0 += 5;
}

let component_values = query.get_many_unique(entity_set).unwrap();

assert_eq!(component_values, [&A(5), &A(6), &A(7)]);

assert_eq!(
    match query
        .get_many_unique_mut(UniqueEntityArray::from([wrong_entity]))
        .unwrap_err()
    {
        QueryEntityError::NotSpawned(error) => error.entity(),
        _ => panic!(),
    },
    wrong_entity
);
assert_eq!(
    match query
        .get_many_unique_mut(UniqueEntityArray::from([invalid_entity]))
        .unwrap_err()
    {
        QueryEntityError::QueryDoesNotMatch(entity, _) => entity,
        _ => panic!(),
    },
    invalid_entity
);
```
# See also

- [`get_many_unique`](Self::get_many) to get read-only query items.

```rust
fn get_many_unique_mut<const N>(self: & mut Self, entities: UniqueEntityArray<N>) -> Result<[<D as >::Item; N], QueryEntityError>
```



## bevy_ecs::system::query::Query::get_mut

*Function*

Returns the query item for the given [`Entity`].

In case of a nonexisting entity or mismatched component, a [`QueryEntityError`] is returned instead.

This is always guaranteed to run in `O(1)` time.

# Example

Here, `get_mut` is used to retrieve the exact query item of the entity specified by the `PoisonedCharacter` resource.

```
# use bevy_ecs::prelude::*;
#
# #[derive(Resource)]
# struct PoisonedCharacter { character_id: Entity }
# #[derive(Component)]
# struct Health(u32);
#
fn poison_system(mut query: Query<&mut Health>, poisoned: Res<PoisonedCharacter>) {
    if let Ok(mut health) = query.get_mut(poisoned.character_id) {
        health.0 -= 1;
    }
}
# bevy_ecs::system::assert_is_system(poison_system);
```

# See also

- [`get`](Self::get) to get a read-only query item.

```rust
fn get_mut(self: & mut Self, entity: Entity) -> Result<<D as >::Item, QueryEntityError>
```



## bevy_ecs::system::query::Query::into_readonly

*Function*

Returns another `Query` from this that fetches the read-only version of the query items.

For example, `Query<(&mut D1, &D2, &mut D3), With<F>>` will become `Query<(&D1, &D2, &D3), With<F>>`.
This can be useful when working around the borrow checker,
or reusing functionality between systems via functions that accept query types.

# See also

[`as_readonly`](Self::as_readonly) for a version that borrows the `Query` instead of consuming it.

```rust
fn into_readonly(self: Self) -> Query<'w, 's, <D as >::ReadOnly, F>
```



## bevy_ecs::system::query::Query::is_empty

*Function*

Returns `true` if there are no query items.

This is equivalent to `self.iter().next().is_none()`, and thus the worst case runtime will be `O(n)`
where `n` is the number of *potential* matches. This can be notably expensive for queries that rely
on non-archetypal filters such as [`Added`], [`Changed`] or [`Spawned`] which must individually check
each query result for a match.

# Example

Here, the score is increased only if an entity with a `Player` component is present in the world:

```
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct Player;
# #[derive(Resource)]
# struct Score(u32);
fn update_score_system(query: Query<(), With<Player>>, mut score: ResMut<Score>) {
    if !query.is_empty() {
        score.0 += 1;
    }
}
# bevy_ecs::system::assert_is_system(update_score_system);
```

[`Added`]: crate::query::Added
[`Changed`]: crate::query::Changed
[`Spawned`]: crate::query::Spawned

```rust
fn is_empty(self: &Self) -> bool
```



## bevy_ecs::system::query::Query::iter

*Function*

Returns an [`Iterator`] over the read-only query items.

This iterator is always guaranteed to return results from each matching entity once and only once.
Iteration order is not guaranteed.

# Example

Here, the `report_names_system` iterates over the `Player` component of every entity that contains it:

```
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct Player { name: String }
#
fn report_names_system(query: Query<&Player>) {
    for player in &query {
        println!("Say hello to {}!", player.name);
    }
}
# bevy_ecs::system::assert_is_system(report_names_system);
```

# See also

[`iter_mut`](Self::iter_mut) for mutable query items.

```rust
fn iter(self: &Self) -> QueryIter<'s, <D as >::ReadOnly, F>
```



## bevy_ecs::system::query::Query::iter_combinations

*Function*

Returns a [`QueryCombinationIter`] over all combinations of `K` read-only query items without repetition.

This iterator is always guaranteed to return results from each unique pair of matching entities.
Iteration order is not guaranteed.

# Example

```
# use bevy_ecs::prelude::*;
# #[derive(Component)]
# struct ComponentA;
#
fn some_system(query: Query<&ComponentA>) {
    for [a1, a2] in query.iter_combinations() {
        // ...
    }
}
```

# See also

- [`iter_combinations_mut`](Self::iter_combinations_mut) for mutable query item combinations.
- [`iter_combinations_inner`](Self::iter_combinations_inner) for mutable query item combinations with the full `'world` lifetime.

```rust
fn iter_combinations<const K>(self: &Self) -> QueryCombinationIter<'s, <D as >::ReadOnly, F, K>
```



## bevy_ecs::system::query::Query::iter_combinations_inner

*Function*

Returns a [`QueryCombinationIter`] over all combinations of `K` query items without repetition.
This consumes the [`Query`] to return results with the actual "inner" world lifetime.

This iterator is always guaranteed to return results from each unique pair of matching entities.
Iteration order is not guaranteed.

# Example

```
# use bevy_ecs::prelude::*;
# #[derive(Component)]
# struct ComponentA;
fn some_system(query: Query<&mut ComponentA>) {
    let mut combinations = query.iter_combinations_inner();
    while let Some([mut a1, mut a2]) = combinations.fetch_next() {
        // mutably access components data
    }
}
```

# See also

- [`iter_combinations`](Self::iter_combinations) for read-only query item combinations.
- [`iter_combinations_mut`](Self::iter_combinations_mut) for mutable query item combinations.

```rust
fn iter_combinations_inner<const K>(self: Self) -> QueryCombinationIter<'w, 's, D, F, K>
```



## bevy_ecs::system::query::Query::iter_combinations_mut

*Function*

Returns a [`QueryCombinationIter`] over all combinations of `K` query items without repetition.

This iterator is always guaranteed to return results from each unique pair of matching entities.
Iteration order is not guaranteed.

# Example

```
# use bevy_ecs::prelude::*;
# #[derive(Component)]
# struct ComponentA;
fn some_system(mut query: Query<&mut ComponentA>) {
    let mut combinations = query.iter_combinations_mut();
    while let Some([mut a1, mut a2]) = combinations.fetch_next() {
        // mutably access components data
    }
}
```

# See also

- [`iter_combinations`](Self::iter_combinations) for read-only query item combinations.
- [`iter_combinations_inner`](Self::iter_combinations_inner) for mutable query item combinations with the full `'world` lifetime.

```rust
fn iter_combinations_mut<const K>(self: & mut Self) -> QueryCombinationIter<'s, D, F, K>
```



## bevy_ecs::system::query::Query::iter_inner

*Function*

Returns an [`Iterator`] over the query items, with the actual "inner" world lifetime.

This iterator is always guaranteed to return results from each matching entity once and only once.
Iteration order is not guaranteed.

If the [`QueryData`] does not implement [`IterQueryData`],
then it is not sound to yield multiple items concurrently
and the resulting [`QueryIter`] will not implement [`Iterator`].
To iterate over the items in that case,
use the [`QueryIter::fetch_next()`](crate::query::QueryIter::fetch_next) method,
which ensures only one item is alive at a time.

# Example

Here, the `report_names_system` iterates over the `Player` component of every entity
that contains it:

```
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct Player { name: String }
#
fn report_names_system(query: Query<&Player>) {
    for player in &query {
        println!("Say hello to {}!", player.name);
    }
}
# bevy_ecs::system::assert_is_system(report_names_system);
```

```rust
fn iter_inner(self: Self) -> QueryIter<'w, 's, D, F>
```



## bevy_ecs::system::query::Query::iter_many

*Function*

Returns an [`Iterator`] over the read-only query items generated from an [`Entity`] list.

Items are returned in the order of the list of entities, and may not be unique if the input
doesn't guarantee uniqueness.
In case of a nonexisting entity or mismatched component, a [`QueryEntityError`] is generated instead.

# Examples

```
# use bevy_ecs::prelude::*;
# #[derive(Component)]
# struct Counter {
#     value: i32
# }
#
// A component containing an entity list.
#[derive(Component)]
struct Friends {
    list: Vec<Entity>,
}

fn matching_system(
    friends_query: Query<&Friends>,
    counter_query: Query<&Counter>,
) {
    for friends in &friends_query {
        for counter in counter_query.iter_many(&friends.list).matched() {
            println!("Friend's counter: {}", counter.value);
        }
    }
}

fn unwrapping_system(
    friends_query: Query<&Friends>,
    counter_query: Query<&Counter>,
) {
    for friends in &friends_query {
        for counter in counter_query.iter_many(&friends.list).unwrapped() {
            println!("Friend's counter: {}", counter.value);
        }
    }
}

fn error_system(
    friends_query: Query<&Friends>,
    counter_query: Query<&Counter>,
) -> Result<(), BevyError> {
    for friends in &friends_query {
        for counter_result in counter_query.iter_many(&friends.list) {
            let counter = counter_result?;
            println!("Friend's counter: {}", counter.value);
        }
    }
    Ok(())
}
# bevy_ecs::system::assert_is_system(matching_system);
# bevy_ecs::system::assert_is_system(unwrapping_system);
# bevy_ecs::system::assert_is_system::<(), Result<(), BevyError>, _>(error_system);
```

# See also

- [`iter_many_mut`](Self::iter_many_mut) to get mutable query items.
- [`iter_many_inner`](Self::iter_many_inner) to get mutable query items with the full `'world` lifetime.

```rust
fn iter_many<EntityList>(self: &Self, entities: EntityList) -> QueryManyIter<'s, <D as >::ReadOnly, F, <EntityList as >::IntoIter>
```



## bevy_ecs::system::query::Query::iter_many_inner

*Function*

Returns an iterator over the query items generated from an [`Entity`] list.
This consumes the [`Query`] to return results with the actual "inner" world lifetime.

Items are returned in the order of the list of entities, and may not be unique if the input
doesn't guarantee uniqueness.
In case of a nonexisting entity or mismatched component, a [`QueryEntityError`] is generated instead.

# See also

- [`iter_many`](Self::iter_many) to get read-only query items.
- [`iter_many_mut`](Self::iter_many_mut) to get mutable query items.

```rust
fn iter_many_inner<EntityList>(self: Self, entities: EntityList) -> QueryManyIter<'w, 's, D, F, <EntityList as >::IntoIter>
```



## bevy_ecs::system::query::Query::iter_many_mut

*Function*

Returns an iterator over the query items generated from an [`Entity`] list.

Items are returned in the order of the list of entities, and may not be unique if the input
doesn't guarantee uniqueness.
In case of a nonexisting entity or mismatched component, a [`QueryEntityError`] is generated instead.

# Examples

```
# use bevy_ecs::prelude::*;
#[derive(Component)]
struct Counter {
    value: i32
}

#[derive(Component)]
struct Friends {
    list: Vec<Entity>,
}

fn system(
    friends_query: Query<&Friends>,
    mut counter_query: Query<&mut Counter>,
) {
    for friends in &friends_query {
        let mut iter = counter_query.iter_many_mut(&friends.list).matched();
        while let Some(mut counter) = iter.fetch_next() {
            println!("Friend's counter: {}", counter.value);
            counter.value += 1;
        }
    }
}
# bevy_ecs::system::assert_is_system(system);
```
# See also

- [`iter_many`](Self::iter_many) to get read-only query items.
- [`iter_many_inner`](Self::iter_many_inner) to get mutable query items with the full `'world` lifetime.

```rust
fn iter_many_mut<EntityList>(self: & mut Self, entities: EntityList) -> QueryManyIter<'s, D, F, <EntityList as >::IntoIter>
```



## bevy_ecs::system::query::Query::iter_many_unique

*Function*

Returns an [`Iterator`] over the unique read-only query items generated from an [`EntitySet`].

Items are returned in the order of the list of entities.
In case of a nonexisting entity or mismatched component, a [`QueryEntityError`] is generated instead.

# Example

```
# use bevy_ecs::{prelude::*, entity::{EntitySet, UniqueEntityIter}};
# use core::slice;
# #[derive(Component)]
# struct Counter {
#     value: i32
# }
#
// `Friends` ensures that it only lists unique entities.
#[derive(Component)]
struct Friends {
    unique_list: Vec<Entity>,
}

impl<'a> IntoIterator for &'a Friends {

    type Item = &'a Entity;
    type IntoIter = UniqueEntityIter<slice::Iter<'a, Entity>>;

    fn into_iter(self) -> Self::IntoIter {
        // SAFETY: `Friends` ensures that it unique_list contains only unique entities.
       unsafe { UniqueEntityIter::from_iter_unchecked(self.unique_list.iter()) }
    }
}

fn system(
    friends_query: Query<&Friends>,
    counter_query: Query<&Counter>,
) {
    for friends in &friends_query {
        for counter in counter_query.iter_many_unique(friends).matched() {
            println!("Friend's counter: {:?}", counter.value);
        }
    }
}
# bevy_ecs::system::assert_is_system(system);
```

# See also

- [`iter_many_unique_mut`](Self::iter_many_unique_mut) to get mutable query items.
- [`iter_many_unique_inner`](Self::iter_many_unique_inner) to get with the actual "inner" world lifetime.

```rust
fn iter_many_unique<EntityList>(self: &Self, entities: EntityList) -> QueryManyUniqueIter<'s, <D as >::ReadOnly, F, <EntityList as >::IntoIter>
```



## bevy_ecs::system::query::Query::iter_many_unique_inner

*Function*

Returns an iterator over the unique query items generated from an [`EntitySet`].
This consumes the [`Query`] to return results with the actual "inner" world lifetime.

Items are returned in the order of the list of entities.
In case of a nonexisting entity or mismatched component, a [`QueryEntityError`] is generated instead.

# Examples

```
# use bevy_ecs::{prelude::*, entity::{EntitySet, UniqueEntityIter}};
# use core::slice;
#[derive(Component)]
struct Counter {
    value: i32
}

// `Friends` ensures that it only lists unique entities.
#[derive(Component)]
struct Friends {
    unique_list: Vec<Entity>,
}

impl<'a> IntoIterator for &'a Friends {
    type Item = &'a Entity;
    type IntoIter = UniqueEntityIter<slice::Iter<'a, Entity>>;

    fn into_iter(self) -> Self::IntoIter {
        // SAFETY: `Friends` ensures that it unique_list contains only unique entities.
        unsafe { UniqueEntityIter::from_iter_unchecked(self.unique_list.iter()) }
    }
}

fn system(
    friends_query: Query<&Friends>,
    mut counter_query: Query<&mut Counter>,
) {
    let friends = friends_query.single().unwrap();
    for mut counter in counter_query.iter_many_unique_inner(friends).matched() {
        println!("Friend's counter: {:?}", counter.value);
        counter.value += 1;
    }
}
# bevy_ecs::system::assert_is_system(system);
```
# See also

- [`iter_many_unique`](Self::iter_many_unique) to get read-only query items.
- [`iter_many_unique_mut`](Self::iter_many_unique_mut) to get mutable query items.

```rust
fn iter_many_unique_inner<EntityList>(self: Self, entities: EntityList) -> QueryManyUniqueIter<'w, 's, D, F, <EntityList as >::IntoIter>
```



## bevy_ecs::system::query::Query::iter_many_unique_mut

*Function*

Returns an iterator over the unique query items generated from an [`EntitySet`].

Items are returned in the order of the list of entities.
In case of a nonexisting entity or mismatched component, a [`QueryEntityError`] is generated instead.

# Examples

```
# use bevy_ecs::{prelude::*, entity::{EntitySet, UniqueEntityIter}};
# use core::slice;
#[derive(Component)]
struct Counter {
    value: i32
}

// `Friends` ensures that it only lists unique entities.
#[derive(Component)]
struct Friends {
    unique_list: Vec<Entity>,
}

impl<'a> IntoIterator for &'a Friends {
    type Item = &'a Entity;
    type IntoIter = UniqueEntityIter<slice::Iter<'a, Entity>>;

    fn into_iter(self) -> Self::IntoIter {
        // SAFETY: `Friends` ensures that it unique_list contains only unique entities.
        unsafe { UniqueEntityIter::from_iter_unchecked(self.unique_list.iter()) }
    }
}

fn system(
    friends_query: Query<&Friends>,
    mut counter_query: Query<&mut Counter>,
) {
    for friends in &friends_query {
        for mut counter in counter_query.iter_many_unique_mut(friends).matched() {
            println!("Friend's counter: {:?}", counter.value);
            counter.value += 1;
        }
    }
}
# bevy_ecs::system::assert_is_system(system);
```
# See also

- [`iter_many_unique`](Self::iter_many_unique) to get read-only query items.
- [`iter_many_unique_inner`](Self::iter_many_unique_inner) to get with the actual "inner" world lifetime.

```rust
fn iter_many_unique_mut<EntityList>(self: & mut Self, entities: EntityList) -> QueryManyUniqueIter<'s, D, F, <EntityList as >::IntoIter>
```



## bevy_ecs::system::query::Query::iter_mut

*Function*

Returns an [`Iterator`] over the query items.

This iterator is always guaranteed to return results from each matching entity once and only once.
Iteration order is not guaranteed.

If the [`QueryData`] does not implement [`IterQueryData`],
then it is not sound to yield multiple items concurrently
and the resulting [`QueryIter`] will not implement [`Iterator`].
To iterate over the items in that case,
use the [`QueryIter::fetch_next()`](crate::query::QueryIter::fetch_next) method,
which ensures only one item is alive at a time.

# Example

Here, the `gravity_system` updates the `Velocity` component of every entity that contains it:

```
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct Velocity { x: f32, y: f32, z: f32 }
fn gravity_system(mut query: Query<&mut Velocity>) {
    const DELTA: f32 = 1.0 / 60.0;
    for mut velocity in &mut query {
        velocity.y -= 9.8 * DELTA;
    }
}
# bevy_ecs::system::assert_is_system(gravity_system);
```

# See also

[`iter`](Self::iter) for read-only query items.

```rust
fn iter_mut(self: & mut Self) -> QueryIter<'s, D, F>
```



## bevy_ecs::system::query::Query::join

*Function*

Returns a [`QueryLens`] that can be used to get a query with the combined fetch.

For example, this can take a `Query<&A>` and a `Query<&B>` and return a `Query<(&A, &B)>`.
The returned query will only return items with both `A` and `B`. Note that since filters
are dropped, non-archetypal filters like `Added`, `Changed` and `Spawned` will not be respected.
To maintain or change filter terms see `Self::join_filtered`.

## Example

```rust
# use bevy_ecs::prelude::*;
# use bevy_ecs::system::QueryLens;
#
# #[derive(Component)]
# struct Transform;
#
# #[derive(Component)]
# struct Player;
#
# #[derive(Component)]
# struct Enemy;
#
# let mut world = World::default();
# world.spawn((Transform, Player));
# world.spawn((Transform, Enemy));

fn system(
    mut transforms: Query<&Transform>,
    mut players: Query<&Player>,
    mut enemies: Query<&Enemy>
) {
    let mut players_transforms: QueryLens<(&Transform, &Player)> = transforms.join(&mut players);
    for (transform, player) in &players_transforms.query() {
        // do something with a and b
    }

    let mut enemies_transforms: QueryLens<(&Transform, &Enemy)> = transforms.join(&mut enemies);
    for (transform, enemy) in &enemies_transforms.query() {
        // do something with a and b
    }
}

# let mut schedule = Schedule::default();
# schedule.add_systems(system);
# schedule.run(&mut world);
```
## Panics

This will panic if `NewD` is not a subset of the union of the original fetch `Q` and `OtherD`.

## Allowed Transmutes

Like `transmute_lens` the query terms can be changed with some restrictions.
See [`Self::transmute_lens`] for more details.

```rust
fn join<'a, OtherD, NewD>(self: &'a  mut Self, other: &'a  mut Query<OtherD>) -> QueryLens<'a, NewD>
```



## bevy_ecs::system::query::Query::join_filtered

*Function*

Equivalent to [`Self::join`] but also includes a [`QueryFilter`] type.

Note that the lens with iterate a subset of the original queries' tables
and archetypes. This means that additional archetypal query terms like
`With` and `Without` will not necessarily be respected and non-archetypal
terms like `Added`, `Changed` and `Spawned` will only be respected if they
are in the type signature.

```rust
fn join_filtered<'a, OtherD, OtherF, NewD, NewF>(self: &'a  mut Self, other: &'a  mut Query<OtherD, OtherF>) -> QueryLens<'a, NewD, NewF>
```



## bevy_ecs::system::query::Query::join_inner

*Function*

Returns a [`QueryLens`] that can be used to get a query with the combined fetch.
This consumes the [`Query`] to return results with the actual "inner" world lifetime.

For example, this can take a `Query<&A>` and a `Query<&B>` and return a `Query<(&A, &B)>`.
The returned query will only return items with both `A` and `B`. Note that since filters
are dropped, non-archetypal filters like `Added`, `Changed` and `Spawned` will not be respected.
To maintain or change filter terms see `Self::join_filtered`.

## Panics

This will panic if `NewD` is not a subset of the union of the original fetch `Q` and `OtherD`.

## Allowed Transmutes

Like `transmute_lens` the query terms can be changed with some restrictions.
See [`Self::transmute_lens`] for more details.

# See also

- [`join`](Self::join) to join using a mutable borrow of the [`Query`].

```rust
fn join_inner<OtherD, NewD>(self: Self, other: Query<'w, OtherD>) -> QueryLens<'w, NewD>
```



## bevy_ecs::system::query::Query::par_iter

*Function*

Returns a parallel iterator over the query results for the given [`World`].

This parallel iterator is always guaranteed to return results from each matching entity once and
only once.  Iteration order and thread assignment is not guaranteed.

If the `multithreaded` feature is disabled, iterating with this operates identically to [`Iterator::for_each`]
on [`QueryIter`].

This can only be called for read-only queries, see [`par_iter_mut`] for write-queries.

Note that you must use the `for_each` method to iterate over the
results, see [`par_iter_mut`] for an example.

[`par_iter_mut`]: Self::par_iter_mut
[`World`]: crate::world::World

```rust
fn par_iter(self: &Self) -> QueryParIter<'s, <D as >::ReadOnly, F>
```



## bevy_ecs::system::query::Query::par_iter_many

*Function*

Returns a parallel iterator over the read-only query items generated from an [`Entity`] list.

In case of a nonexisting entity or mismatched component, a [`QueryEntityError`] is generated instead.
Iteration order and thread assignment is not guaranteed.

If the `multithreaded` feature is disabled, iterating with this operates identically to [`Iterator::for_each`]
on [`QueryManyIter`].

This can only be called for read-only queries. To avoid potential aliasing, there is no `par_iter_many_mut` equivalent.
See [`par_iter_many_unique_mut`] for an alternative using [`EntitySet`].

Note that you must use the `for_each` method to iterate over the
results, see [`par_iter_mut`] for an example.

[`par_iter_many_unique_mut`]: Self::par_iter_many_unique_mut
[`par_iter_mut`]: Self::par_iter_mut

```rust
fn par_iter_many<EntityList>(self: &Self, entities: EntityList) -> QueryParManyIter<'s, <D as >::ReadOnly, F, <EntityList as >::Item>
```



## bevy_ecs::system::query::Query::par_iter_many_unique

*Function*

Returns a parallel iterator over the unique read-only query items generated from an [`EntitySet`].

Iteration order and thread assignment is not guaranteed.
In case of a nonexisting entity or mismatched component, a [`QueryEntityError`] is generated instead.

If the `multithreaded` feature is disabled, iterating with this operates identically to [`Iterator::for_each`]
on [`QueryManyUniqueIter`].

This can only be called for read-only queries, see [`par_iter_many_unique_mut`] for write-queries.

Note that you must use the `for_each` method to iterate over the
results, see [`par_iter_mut`] for an example.

[`par_iter_many_unique_mut`]: Self::par_iter_many_unique_mut
[`par_iter_mut`]: Self::par_iter_mut

```rust
fn par_iter_many_unique<EntityList>(self: &Self, entities: EntityList) -> QueryParManyUniqueIter<'s, <D as >::ReadOnly, F, <EntityList as >::Item>
```



## bevy_ecs::system::query::Query::par_iter_many_unique_mut

*Function*

Returns a parallel iterator over the unique query items generated from an [`EntitySet`].

Iteration order and thread assignment is not guaranteed.
In case of a nonexisting entity or mismatched component, a [`QueryEntityError`] is generated instead.

If the `multithreaded` feature is disabled, iterating with this operates identically to [`Iterator::for_each`]
on [`QueryManyUniqueIter`].

This can only be called for mutable queries, see [`par_iter_many_unique`] for read-only-queries.

Note that you must use the `for_each` method to iterate over the
results, see [`par_iter_mut`] for an example.

[`par_iter_many_unique`]: Self::par_iter_many_unique
[`par_iter_mut`]: Self::par_iter_mut

```rust
fn par_iter_many_unique_mut<EntityList>(self: & mut Self, entities: EntityList) -> QueryParManyUniqueIter<'s, D, F, <EntityList as >::Item>
```



## bevy_ecs::system::query::Query::par_iter_mut

*Function*

Returns a parallel iterator over the query results for the given [`World`].

This parallel iterator is always guaranteed to return results from each matching entity once and
only once.  Iteration order and thread assignment is not guaranteed.

If the `multithreaded` feature is disabled, iterating with this operates identically to [`Iterator::for_each`]
on [`QueryIter`].

This can only be called for mutable queries, see [`par_iter`] for read-only-queries.

# Example

Here, the `gravity_system` updates the `Velocity` component of every entity that contains it:

```
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct Velocity { x: f32, y: f32, z: f32 }
fn gravity_system(mut query: Query<&mut Velocity>) {
    const DELTA: f32 = 1.0 / 60.0;
    query.par_iter_mut().for_each(|mut velocity| {
        velocity.y -= 9.8 * DELTA;
    });
}
# bevy_ecs::system::assert_is_system(gravity_system);
```

[`par_iter`]: Self::par_iter
[`World`]: crate::world::World

```rust
fn par_iter_mut(self: & mut Self) -> QueryParIter<'s, D, F>
```



## bevy_ecs::system::query::Query::reborrow

*Function*

Returns a new `Query` reborrowing the access from this one. The current query will be unusable
while the new one exists.

# Example

For example this allows to call other methods or other systems that require an owned `Query` without
completely giving up ownership of it.

```
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct ComponentA;

fn helper_system(query: Query<&ComponentA>) { /* ... */}

fn system(mut query: Query<&ComponentA>) {
    helper_system(query.reborrow());
    // Can still use query here:
    for component in &query {
        // ...
    }
}
```

```rust
fn reborrow(self: & mut Self) -> Query<'s, D, F>
```



## bevy_ecs::system::query::Query::single

*Function*

Returns a single read-only query item when there is exactly one entity matching the query.

If the number of query items is not exactly one, a [`QuerySingleError`] is returned instead.

# Example

```
# use bevy_ecs::prelude::*;
# use bevy_ecs::query::QuerySingleError;
# #[derive(Component)]
# struct PlayerScore(i32);
fn player_scoring_system(query: Query<&PlayerScore>) {
    match query.single() {
        Ok(PlayerScore(score)) => {
            println!("Score: {}", score);
        }
        Err(QuerySingleError::NoEntities(_)) => {
            println!("Error: There is no player!");
        }
        Err(QuerySingleError::MultipleEntities(_)) => {
            println!("Error: There is more than one player!");
        }
    }
}
# bevy_ecs::system::assert_is_system(player_scoring_system);
```

# See also

- [`single_mut`](Self::single_mut) to get the mutable query item.

```rust
fn single(self: &Self) -> Result<ROQueryItem<'s, D>, QuerySingleError>
```



## bevy_ecs::system::query::Query::single_mut

*Function*

Returns a single query item when there is exactly one entity matching the query.

If the number of query items is not exactly one, a [`QuerySingleError`] is returned instead.

# Example

```
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct Player;
# #[derive(Component)]
# struct Health(u32);
#
fn regenerate_player_health_system(mut query: Query<&mut Health, With<Player>>) {
    let mut health = query.single_mut().expect("Error: Could not find a single player.");
    health.0 += 1;
}
# bevy_ecs::system::assert_is_system(regenerate_player_health_system);
```

# See also

- [`single`](Self::single) to get the read-only query item.

```rust
fn single_mut(self: & mut Self) -> Result<<D as >::Item, QuerySingleError>
```



## bevy_ecs::system::query::Query::transmute_lens

*Function*

Returns a [`QueryLens`] that can be used to construct a new [`Query`] giving more
restrictive access to the entities matched by the current query.

A transmute is valid only if `NewD` has a subset of the read, write, and required access
of the current query. A precise description of the access required by each parameter
type is given in the table below, but typical uses are to:
* Remove components, e.g. `Query<(&A, &B)>` to `Query<&A>`.
* Retrieve an existing component with reduced or equal access, e.g. `Query<&mut A>` to `Query<&A>`
  or `Query<&T>` to `Query<Ref<T>>`.
* Add parameters with no new access, for example adding an `Entity` parameter.

Note that since filter terms are dropped, non-archetypal filters like
[`Added`], [`Changed`] and [`Spawned`] will not be respected. To maintain or change filter
terms see [`Self::transmute_lens_filtered`].

|`QueryData` parameter type|Access required|
|----|----|
|[`Entity`], [`EntityLocation`], [`SpawnDetails`], [`&Archetype`], [`Has<T>`], [`PhantomData<T>`]|No access|
|[`EntityMut`]|Read and write access to all components, but no required access|
|[`EntityRef`]|Read access to all components, but no required access|
|`&T`, [`Ref<T>`]|Read and required access to `T`|
|`&mut T`, [`Mut<T>`]|Read, write and required access to `T`|
|[`Option<T>`], [`AnyOf<(D, ...)>`]|Read and write access to `T`, but no required access|
|Tuples of query data and<br/>`#[derive(QueryData)]` structs|The union of the access of their subqueries|
|[`FilteredEntityRef`], [`FilteredEntityMut`]|Determined by the [`QueryBuilder`] used to construct them. Any query can be transmuted to them, and they will receive the access of the source query. When combined with other `QueryData`, they will receive any access of the source query that does not conflict with the other data|

`transmute_lens` drops filter terms, but [`Self::transmute_lens_filtered`] supports returning a [`QueryLens`] with a new
filter type - the access required by filter parameters are as follows.

|`QueryFilter` parameter type|Access required|
|----|----|
|[`Added<T>`], [`Changed<T>`]|Read and required access to `T`|
|[`With<T>`], [`Without<T>`]|No access|
|[`Or<(T, ...)>`]|Read access of the subqueries, but no required access|
|Tuples of query filters and `#[derive(QueryFilter)]` structs|The union of the access of their subqueries|

[`Added`]: crate::query::Added
[`Added<T>`]: crate::query::Added
[`AnyOf<(D, ...)>`]: crate::query::AnyOf
[`&Archetype`]: crate::archetype::Archetype
[`Changed`]: crate::query::Changed
[`Changed<T>`]: crate::query::Changed
[`EntityMut`]: crate::world::EntityMut
[`EntityLocation`]: crate::entity::EntityLocation
[`EntityRef`]: crate::world::EntityRef
[`FilteredEntityRef`]: crate::world::FilteredEntityRef
[`FilteredEntityMut`]: crate::world::FilteredEntityMut
[`Has<T>`]: crate::query::Has
[`Mut<T>`]: crate::world::Mut
[`Or<(T, ...)>`]: crate::query::Or
[`QueryBuilder`]: crate::query::QueryBuilder
[`Ref<T>`]: crate::world::Ref
[`SpawnDetails`]: crate::query::SpawnDetails
[`Spawned`]: crate::query::Spawned
[`With<T>`]: crate::query::With
[`Without<T>`]: crate::query::Without

## Panics

This will panic if the access required by `NewD` is not a subset of that required by
the original fetch `D`.

## Example

```rust
# use bevy_ecs::prelude::*;
# use bevy_ecs::system::QueryLens;
#
# #[derive(Component)]
# struct A(usize);
#
# #[derive(Component)]
# struct B(usize);
#
# let mut world = World::new();
#
# world.spawn((A(10), B(5)));
#
fn reusable_function(lens: &mut QueryLens<&A>) {
    assert_eq!(lens.query().single().unwrap().0, 10);
}

// We can use the function in a system that takes the exact query.
fn system_1(mut query: Query<&A>) {
    reusable_function(&mut query.as_query_lens());
}

// We can also use it with a query that does not match exactly
// by transmuting it.
fn system_2(mut query: Query<(&mut A, &B)>) {
    let mut lens = query.transmute_lens::<&A>();
    reusable_function(&mut lens);
}

# let mut schedule = Schedule::default();
# schedule.add_systems((system_1, system_2));
# schedule.run(&mut world);
```

### Examples of valid transmutes

```rust
# use bevy_ecs::{
#     prelude::*,
#     archetype::Archetype,
#     entity::EntityLocation,
#     query::{QueryData, QueryFilter, SingleEntityQueryData},
#     world::{FilteredEntityMut, FilteredEntityRef},
# };
# use std::marker::PhantomData;
#
# fn assert_valid_transmute<OldD: QueryData, NewD: SingleEntityQueryData>() {
#     assert_valid_transmute_filtered::<OldD, (), NewD, ()>();
# }
#
# fn assert_valid_transmute_filtered<OldD: QueryData, OldF: QueryFilter, NewD: SingleEntityQueryData, NewF: QueryFilter>() {
#     let mut world = World::new();
#     // Make sure all components in the new query are initialized
#     let state = world.query_filtered::<NewD, NewF>();
#     let state = world.query_filtered::<OldD, OldF>();
#     state.transmute_filtered::<NewD, NewF>(&world);
# }
#
# #[derive(Component)]
# struct T;
#
# #[derive(Component)]
# struct U;
#
# #[derive(Component)]
# struct V;
#
// `&mut T` and `Mut<T>` access the same data and can be transmuted to each other,
// `&T` and `Ref<T>` access the same data and can be transmuted to each other,
// and mutable versions can be transmuted to read-only versions
assert_valid_transmute::<&mut T, &T>();
assert_valid_transmute::<&mut T, Mut<T>>();
assert_valid_transmute::<Mut<T>, &mut T>();
assert_valid_transmute::<&T, Ref<T>>();
assert_valid_transmute::<Ref<T>, &T>();

// The structure can be rearranged, or subqueries dropped
assert_valid_transmute::<(&T, &U), &T>();
assert_valid_transmute::<((&T, &U), &V), (&T, (&U, &V))>();
assert_valid_transmute::<Option<(&T, &U)>, (Option<&T>, Option<&U>)>();

// Queries with no access can be freely added
assert_valid_transmute::<
    &T,
    (&T, Entity, EntityLocation, &Archetype, Has<U>, PhantomData<T>),
>();

// Required access can be transmuted to optional,
// and optional access can be transmuted to other optional access
assert_valid_transmute::<&T, Option<&T>>();
assert_valid_transmute::<AnyOf<(&mut T, &mut U)>, Option<&T>>();
// Note that removing subqueries from `AnyOf` will result
// in an `AnyOf` where all subqueries can yield `None`!
assert_valid_transmute::<AnyOf<(&T, &U, &V)>, AnyOf<(&T, &U)>>();
assert_valid_transmute::<EntityMut, Option<&mut T>>();

// Anything can be transmuted to `FilteredEntityRef` or `FilteredEntityMut`
// This will create a `FilteredEntityMut` that only has read access to `T`
assert_valid_transmute::<&T, FilteredEntityMut>();
// This will create a `FilteredEntityMut` that has no access to `T`,
// read access to `U`, and write access to `V`.
assert_valid_transmute::<(&mut T, &mut U, &mut V), (&mut T, &U, FilteredEntityMut)>();

// `Added<T>` and `Changed<T>` filters have the same access as `&T` data
// Remember that they are only evaluated on the transmuted query, not the original query!
assert_valid_transmute_filtered::<Entity, Changed<T>, &T, ()>();
assert_valid_transmute_filtered::<&mut T, (), &T, Added<T>>();
// Nested inside of an `Or` filter, they have the same access as `Option<&T>`.
assert_valid_transmute_filtered::<Option<&T>, (), Entity, Or<(Changed<T>, With<U>)>>();
```

```rust
fn transmute_lens<NewD>(self: & mut Self) -> QueryLens<NewD>
```



## bevy_ecs::system::query::Query::transmute_lens_filtered

*Function*

Equivalent to [`Self::transmute_lens`] but also includes a [`QueryFilter`] type.

See [`Self::transmute_lens`] for a description of allowed transmutes.

Note that the lens will iterate the same tables and archetypes as the original query. This means that
additional archetypal query terms like [`With`](crate::query::With) and [`Without`](crate::query::Without)
will not necessarily be respected and non-archetypal terms like [`Added`](crate::query::Added),
[`Changed`](crate::query::Changed) and [`Spawned`](crate::query::Spawned) will only be respected if they
are in the type signature.

```rust
fn transmute_lens_filtered<NewD, NewF>(self: & mut Self) -> QueryLens<NewD, NewF>
```



## bevy_ecs::system::query::Query::transmute_lens_inner

*Function*

Returns a [`QueryLens`] that can be used to construct a new `Query` giving more restrictive
access to the entities matched by the current query.

This consumes the [`Query`] to return results with the actual "inner" world lifetime.

See [`Self::transmute_lens`] for a description of allowed transmutes.

## Panics

This will panic if `NewD` is not a subset of the original fetch `D`

## Example

```rust
# use bevy_ecs::prelude::*;
# use bevy_ecs::system::QueryLens;
#
# #[derive(Component)]
# struct A(usize);
#
# #[derive(Component)]
# struct B(usize);
#
# let mut world = World::new();
#
# world.spawn((A(10), B(5)));
#
fn reusable_function(mut lens: QueryLens<&A>) {
    assert_eq!(lens.query().single().unwrap().0, 10);
}

// We can use the function in a system that takes the exact query.
fn system_1(query: Query<&A>) {
    reusable_function(query.into_query_lens());
}

// We can also use it with a query that does not match exactly
// by transmuting it.
fn system_2(query: Query<(&mut A, &B)>) {
    let mut lens = query.transmute_lens_inner::<&A>();
    reusable_function(lens);
}

# let mut schedule = Schedule::default();
# schedule.add_systems((system_1, system_2));
# schedule.run(&mut world);
```

# See also

- [`transmute_lens`](Self::transmute_lens) to convert to a lens using a mutable borrow of the [`Query`].

```rust
fn transmute_lens_inner<NewD>(self: Self) -> QueryLens<'w, NewD>
```



