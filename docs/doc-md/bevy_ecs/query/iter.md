**bevy_ecs > query > iter**

# Module: query::iter

## Contents

**Structs**

- [`QueryCombinationIter`](#querycombinationiter) - An iterator over `K`-sized combinations of query items without repetition.
- [`QueryContiguousIter`](#querycontiguousiter) - Iterator for contiguous chunks of memory
- [`QueryIter`](#queryiter) - An [`Iterator`] over query results of a [`Query`](crate::system::Query).
- [`QueryManyIter`](#querymanyiter) - An [`Iterator`] over the query items generated from an iterator of [`Entity`]s.
- [`QueryManyMatchedIter`](#querymanymatchediter) - An [`Iterator`] over the query items generated from an iterator of [`Entity`]s.
- [`QueryManyUniqueIter`](#querymanyuniqueiter) - An [`Iterator`] over the query items generated from an iterator of unique [`Entity`]s.
- [`QueryManyUnwrappedIter`](#querymanyunwrappediter) - An [`Iterator`] over the query items generated from an iterator of [`Entity`]s.
- [`QuerySortedIter`](#querysortediter) - An [`Iterator`] over sorted query results of a [`Query`](crate::system::Query).
- [`QuerySortedManyIter`](#querysortedmanyiter) - An [`Iterator`] over sorted query results of a [`QueryManyIter`].

---

## bevy_ecs::query::iter::QueryCombinationIter

*Struct*

An iterator over `K`-sized combinations of query items without repetition.

A combination is an arrangement of a collection of items where order does not matter.

`K` is the number of items that make up each subset, and the number of items returned by the iterator.
`N` is the number of total entities output by the query.

For example, given the list [1, 2, 3, 4], where `K` is 2, the combinations without repeats are
[1, 2], [1, 3], [1, 4], [2, 3], [2, 4], [3, 4].
And in this case, `N` would be defined as 4 since the size of the input list is 4.

The number of combinations depend on how `K` relates to the number of entities matching the [`Query`]:
- if `K = N`, only one combination exists,
- if `K < N`, there are <sub>N</sub>C<sub>K</sub> combinations (see the [performance section] of `Query`),
- if `K > N`, there are no combinations.

The output combination is not guaranteed to have any order of iteration.

# Usage

This type is returned by calling [`Query::iter_combinations`] or [`Query::iter_combinations_mut`].

It implements [`Iterator`] only if it iterates over read-only query items ([learn more]).

In the case of mutable query items, it can be iterated by calling [`fetch_next`] in a `while let` loop.

# Examples

The following example shows how to traverse the iterator when the query items are read-only.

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

The following example shows how `fetch_next` should be called with a `while let` loop to traverse the iterator when the query items are mutable.

```
# use bevy_ecs::prelude::*;
# #[derive(Component)]
# struct ComponentA;
#
fn some_system(mut query: Query<&mut ComponentA>) {
    let mut combinations = query.iter_combinations_mut();
    while let Some([a1, a2]) = combinations.fetch_next() {
        // ...
    }
}
```

[`fetch_next`]: Self::fetch_next
[learn more]: Self#impl-Iterator
[performance section]: crate::system::Query#performance
[`Query`]: crate::system::Query
[`Query::iter_combinations`]: crate::system::Query::iter_combinations
[`Query::iter_combinations_mut`]: crate::system::Query::iter_combinations_mut

**Generic Parameters:**
- 'w
- 's
- D
- F
- const K

**Methods:**

- `fn fetch_next(self: & mut Self) -> Option<[<D as >::Item; K]>` - Get next combination of queried components

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`



## bevy_ecs::query::iter::QueryContiguousIter

*Struct*

Iterator for contiguous chunks of memory

**Generic Parameters:**
- 'w
- 's
- D
- F

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## bevy_ecs::query::iter::QueryIter

*Struct*

An [`Iterator`] over query results of a [`Query`](crate::system::Query).

This struct is created by the [`Query::iter`](crate::system::Query::iter) and
[`Query::iter_mut`](crate::system::Query::iter_mut) methods.

**Generic Parameters:**
- 'w
- 's
- D
- F

**Methods:**

- `fn remaining(self: &Self) -> QueryIter<'w, 's, D, F>` - Creates a new separate iterator yielding the same remaining items of the current one.
- `fn remaining_mut(self: & mut Self) -> QueryIter<'s, D, F>` - Creates a new separate iterator yielding the same remaining items of the current one.
- `fn fetch_next(self: & mut Self) -> Option<<D as >::Item>` - Get the next result from the query.
- `fn sort<L>(self: Self) -> QuerySortedIter<'w, 's, D, F, impl Trait>` - Sorts all query items into a new iterator, using the query lens as a key.
- `fn sort_unstable<L>(self: Self) -> QuerySortedIter<'w, 's, D, F, impl Trait>` - Sorts all query items into a new iterator, using the query lens as a key.
- `fn sort_by<L, impl FnMut(&L::Item<'_, '_>, &L::Item<'_, '_>) -> Ordering>(self: Self, compare: impl Trait) -> QuerySortedIter<'w, 's, D, F, impl Trait>` - Sorts all query items into a new iterator with a comparator function over the query lens.
- `fn sort_unstable_by<L, impl FnMut(&L::Item<'_, '_>, &L::Item<'_, '_>) -> Ordering>(self: Self, compare: impl Trait) -> QuerySortedIter<'w, 's, D, F, impl Trait>` - Sorts all query items into a new iterator with a comparator function over the query lens.
- `fn sort_by_key<L, K, impl FnMut(&L::Item<'_, '_>) -> K>(self: Self, f: impl Trait) -> QuerySortedIter<'w, 's, D, F, impl Trait>` - Sorts all query items into a new iterator with a key extraction function over the query lens.
- `fn sort_unstable_by_key<L, K, impl FnMut(&L::Item<'_, '_>) -> K>(self: Self, f: impl Trait) -> QuerySortedIter<'w, 's, D, F, impl Trait>` - Sorts all query items into a new iterator with a key extraction function over the query lens.
- `fn sort_by_cached_key<L, K, impl FnMut(&L::Item<'_, '_>) -> K>(self: Self, f: impl Trait) -> QuerySortedIter<'w, 's, D, F, impl Trait>` - Sort all query items into a new iterator with a key extraction function over the query lens.

**Traits:** FusedIterator, EntitySetIterator, EntitySetIterator, EntitySetIterator, EntitySetIterator, EntitySetIterator, EntitySetIterator, EntitySetIterator

**Trait Implementations:**

- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, Func>(self: Self, init: B, func: Func) -> B`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ecs::query::iter::QueryManyIter

*Struct*

An [`Iterator`] over the query items generated from an iterator of [`Entity`]s.

Items are returned in the order of the provided iterator.
In case of a nonexisting entity or mismatched component, a [`QueryEntityError`] is generated instead.

This struct is created by the [`Query::iter_many`](crate::system::Query::iter_many) and [`Query::iter_many_mut`](crate::system::Query::iter_many_mut) methods.

**Generic Parameters:**
- 'w
- 's
- D
- F
- I

**Methods:**

- `fn fetch_next_back(self: & mut Self) -> Option<Result<<D as >::Item, QueryEntityError>>` - Get the next result from the back of the query
- `fn fetch_next(self: & mut Self) -> Option<Result<<D as >::Item, QueryEntityError>>` - Get the next result from the query
- `fn unwrapped(self: Self) -> QueryManyUnwrappedIter<Self>` - Creates an iterator which calls [`Result::unwrap`] on each element.
- `fn matched(self: Self) -> QueryManyMatchedIter<Self>` - Creates an iterator which skips entities that don't match the query.
- `fn sort<L>(self: Self) -> QuerySortedManyIter<'w, 's, D, F, impl Trait>` - Sorts all query items into a new iterator, using the query lens as a key.
- `fn sort_unstable<L>(self: Self) -> QuerySortedManyIter<'w, 's, D, F, impl Trait>` - Sorts all query items into a new iterator, using the query lens as a key.
- `fn sort_by<L, impl FnMut(&L::Item<'_, '_>, &L::Item<'_, '_>) -> Ordering>(self: Self, compare: impl Trait) -> QuerySortedManyIter<'w, 's, D, F, impl Trait>` - Sorts all query items into a new iterator with a comparator function over the query lens.
- `fn sort_unstable_by<L, impl FnMut(&L::Item<'_, '_>, &L::Item<'_, '_>) -> Ordering>(self: Self, compare: impl Trait) -> QuerySortedManyIter<'w, 's, D, F, impl Trait>` - Sorts all query items into a new iterator with a comparator function over the query lens.
- `fn sort_by_key<L, K, impl FnMut(&L::Item<'_, '_>) -> K>(self: Self, f: impl Trait) -> QuerySortedManyIter<'w, 's, D, F, impl Trait>` - Sorts all query items into a new iterator with a key extraction function over the query lens.
- `fn sort_unstable_by_key<L, K, impl FnMut(&L::Item<'_, '_>) -> K>(self: Self, f: impl Trait) -> QuerySortedManyIter<'w, 's, D, F, impl Trait>` - Sorts all query items into a new iterator with a key extraction function over the query lens.
- `fn sort_by_cached_key<L, K, impl FnMut(&L::Item<'_, '_>) -> K>(self: Self, f: impl Trait) -> QuerySortedManyIter<'w, 's, D, F, impl Trait>` - Sort all query items into a new iterator with a key extraction function over the query lens.

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`



## bevy_ecs::query::iter::QueryManyMatchedIter

*Struct*

An [`Iterator`] over the query items generated from an iterator of [`Entity`]s.

Items are returned in the order of the provided iterator.
Entities that don't match the query are skipped.

This struct is created by the [`QueryManyIter::matched`] and [`QueryManyUniqueIter::matched`] methods.

**Generic Parameters:**
- I

**Tuple Struct**: `()`

**Methods:**

- `fn fetch_next(self: & mut Self) -> Option<<D as >::Item>` - Get the next result from the query
- `fn fetch_next_back(self: & mut Self) -> Option<<D as >::Item>` - Get the next result from the back of the query

**Traits:** EntitySetIterator, FusedIterator, EntitySetIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`



## bevy_ecs::query::iter::QueryManyUniqueIter

*Struct*

An [`Iterator`] over the query items generated from an iterator of unique [`Entity`]s.

Items are returned in the order of the provided iterator.
Entities that don't match the query are skipped.

In contrast with [`QueryManyIter`], this allows for mutable iteration without a [`fetch_next`] method.

This struct is created by the [`iter_many_unique`] and [`iter_many_unique_mut`] methods on [`Query`].

[`fetch_next`]: QueryManyIter::fetch_next
[`iter_many_unique`]: crate::system::Query::iter_many
[`iter_many_unique_mut`]: crate::system::Query::iter_many_mut
[`Query`]: crate::system::Query

**Generic Parameters:**
- 'w
- 's
- D
- F
- I

**Tuple Struct**: `()`

**Methods:**

- `fn unwrapped(self: Self) -> QueryManyUnwrappedIter<Self>` - Creates an iterator which calls [`Result::unwrap`] on each element.
- `fn matched(self: Self) -> QueryManyMatchedIter<Self>` - Creates an iterator which skips entities that don't match the query.

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`



## bevy_ecs::query::iter::QueryManyUnwrappedIter

*Struct*

An [`Iterator`] over the query items generated from an iterator of [`Entity`]s.

Items are returned in the order of the provided iterator.
In case of a nonexisting entity or mismatched component, iteration will panic.

This struct is created by the [`QueryManyIter::unwrapped`] and [`QueryManyUniqueIter::unwrapped`] methods.

**Generic Parameters:**
- I

**Tuple Struct**: `()`

**Methods:**

- `fn fetch_next(self: & mut Self) -> Option<<D as >::Item>` - Get the next result from the query
- `fn fetch_next_back(self: & mut Self) -> Option<<D as >::Item>` - Get the next result from the back of the query

**Traits:** EntitySetIterator, EntitySetIterator, FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`



## bevy_ecs::query::iter::QuerySortedIter

*Struct*

An [`Iterator`] over sorted query results of a [`Query`](crate::system::Query).

This struct is created by the [`QueryIter::sort`], [`QueryIter::sort_unstable`],
[`QueryIter::sort_by`], [`QueryIter::sort_unstable_by`], [`QueryIter::sort_by_key`],
[`QueryIter::sort_unstable_by_key`], and [`QueryIter::sort_by_cached_key`] methods.

**Generic Parameters:**
- 'w
- 's
- D
- F
- I

**Methods:**

- `fn fetch_next(self: & mut Self) -> Option<<D as >::Item>` - Get the next result from the query.
- `fn fetch_next_back(self: & mut Self) -> Option<<D as >::Item>` - Get the next result from the back of the query.

**Traits:** ExactSizeIterator, FusedIterator, EntitySetIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`



## bevy_ecs::query::iter::QuerySortedManyIter

*Struct*

An [`Iterator`] over sorted query results of a [`QueryManyIter`].

This struct is created by the [`sort`](QueryManyIter), [`sort_unstable`](QueryManyIter),
[`sort_by`](QueryManyIter), [`sort_unstable_by`](QueryManyIter), [`sort_by_key`](QueryManyIter),
[`sort_unstable_by_key`](QueryManyIter), and [`sort_by_cached_key`](QueryManyIter) methods of [`QueryManyIter`].

**Generic Parameters:**
- 'w
- 's
- D
- F
- I

**Methods:**

- `fn fetch_next_back(self: & mut Self) -> Option<Result<<D as >::Item, QueryEntityError>>` - Get the next result from the query
- `fn fetch_next(self: & mut Self) -> Option<Result<<D as >::Item, QueryEntityError>>` - Get the next result from the query

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`



