**bevy_ecs > query > par_iter**

# Module: query::par_iter

## Contents

**Structs**

- [`QueryContiguousParIter`](#querycontiguouspariter) - A parallel iterator over contiguous query results on a
- [`QueryParIter`](#querypariter) - A parallel iterator over query results of a [`Query`](crate::system::Query).
- [`QueryParManyIter`](#queryparmanyiter) - A parallel iterator over the unique query items generated from an [`Entity`] list.
- [`QueryParManyUniqueIter`](#queryparmanyuniqueiter) - A parallel iterator over the unique query items generated from an [`EntitySet`].

---

## bevy_ecs::query::par_iter::QueryContiguousParIter

*Struct*

A parallel iterator over contiguous query results on a
[`Query`](crate::system::Query).

The
[`Query::contiguous_par_iter`](crate::system::Query::contiguous_par_iter)
and
[`Query::contiguous_par_iter_mut`](crate::system::Query::contiguous_par_iter_mut)
methods create instances of this structure.

**Generic Parameters:**
- 'w
- 's
- D
- F

**Methods:**

- `fn batching_strategy(self: Self, strategy: BatchingStrategy) -> Self` - Changes the batching strategy used when iterating.
- `fn for_each<impl Fn(D::Contiguous<'w, 's>) + Send + Sync + Clone>(self: Self, func: impl Trait)` - Runs `func` on each contiguous chunk of query results in parallel.
- `fn for_each_init<T, impl Fn() -> T + Sync + Send + Clone, impl Fn(&mut T, D::Contiguous<'w, 's>) + Send + Sync + Clone>(self: Self, init: impl Trait, func: impl Trait)` - Runs `func` on each query result in parallel on a value returned by `init`.



## bevy_ecs::query::par_iter::QueryParIter

*Struct*

A parallel iterator over query results of a [`Query`](crate::system::Query).

This struct is created by the [`Query::par_iter`](crate::system::Query::par_iter) and
[`Query::par_iter_mut`](crate::system::Query::par_iter_mut) methods.

**Generic Parameters:**
- 'w
- 's
- D
- F

**Methods:**

- `fn batching_strategy(self: Self, strategy: BatchingStrategy) -> Self` - Changes the batching strategy used when iterating.
- `fn for_each<FN>(self: Self, func: FN)` - Runs `func` on each query result in parallel.
- `fn for_each_init<FN, INIT, T>(self: Self, init: INIT, func: FN)` - Runs `func` on each query result in parallel on a value returned by `init`.



## bevy_ecs::query::par_iter::QueryParManyIter

*Struct*

A parallel iterator over the unique query items generated from an [`Entity`] list.

This struct is created by the [`Query::par_iter_many`] method.

[`Entity`]: crate::entity::Entity
[`Query::par_iter_many`]: crate::system::Query::par_iter_many

**Generic Parameters:**
- 'w
- 's
- D
- F
- E

**Methods:**

- `fn batching_strategy(self: Self, strategy: BatchingStrategy) -> Self` - Changes the batching strategy used when iterating.
- `fn for_each<FN>(self: Self, func: FN)` - Runs `func` on each query result in parallel.
- `fn for_each_init<FN, INIT, T>(self: Self, init: INIT, func: FN)` - Runs `func` on each query result in parallel on a value returned by `init`.



## bevy_ecs::query::par_iter::QueryParManyUniqueIter

*Struct*

A parallel iterator over the unique query items generated from an [`EntitySet`].

This struct is created by the [`Query::par_iter_many_unique`] and [`Query::par_iter_many_unique_mut`] methods.

[`EntitySet`]: crate::entity::EntitySet
[`Query::par_iter_many_unique`]: crate::system::Query::par_iter_many_unique
[`Query::par_iter_many_unique_mut`]: crate::system::Query::par_iter_many_unique_mut

**Generic Parameters:**
- 'w
- 's
- D
- F
- E

**Methods:**

- `fn batching_strategy(self: Self, strategy: BatchingStrategy) -> Self` - Changes the batching strategy used when iterating.
- `fn for_each<FN>(self: Self, func: FN)` - Runs `func` on each query result in parallel.
- `fn for_each_init<FN, INIT, T>(self: Self, init: INIT, func: FN)` - Runs `func` on each query result in parallel on a value returned by `init`.



