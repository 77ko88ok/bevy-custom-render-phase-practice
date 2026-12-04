**bevy_ecs > query > iter > QueryIter**

# Module: query::iter::QueryIter

## Contents

**Functions**

- [`fetch_next`](#fetch_next) - Get the next result from the query.
- [`remaining_mut`](#remaining_mut) - Creates a new separate iterator yielding the same remaining items of the current one.
- [`sort`](#sort) - Sorts all query items into a new iterator, using the query lens as a key.
- [`sort_by`](#sort_by) - Sorts all query items into a new iterator with a comparator function over the query lens.
- [`sort_by_cached_key`](#sort_by_cached_key) - Sort all query items into a new iterator with a key extraction function over the query lens.
- [`sort_by_key`](#sort_by_key) - Sorts all query items into a new iterator with a key extraction function over the query lens.
- [`sort_unstable`](#sort_unstable) - Sorts all query items into a new iterator, using the query lens as a key.
- [`sort_unstable_by`](#sort_unstable_by) - Sorts all query items into a new iterator with a comparator function over the query lens.
- [`sort_unstable_by_key`](#sort_unstable_by_key) - Sorts all query items into a new iterator with a key extraction function over the query lens.

---

## bevy_ecs::query::iter::QueryIter::fetch_next

*Function*

Get the next result from the query.

If the [`QueryData`] does not implement [`IterQueryData`],
then it is not sound to yield multiple items concurrently
and the resulting [`QueryIter`] will not implement [`Iterator`].
In that case, this method can be used to iterate over the items
while ensuring only one is alive at a time.

Most queries do implement [`IterQueryData`],
and can use the ordinary [`Iterator::next`]
method or a `for` loop.

# Example

```
# use bevy_ecs::prelude::*;
# #[derive(Component)]
# struct C;
fn system(mut query: Query<&mut C>) {
    let mut iter = query.iter_mut();
    while let Some(mut c) = iter.fetch_next() {
        //
    }
}
# bevy_ecs::system::assert_is_system(system);
```

```rust
fn fetch_next(self: & mut Self) -> Option<<D as >::Item>
```



## bevy_ecs::query::iter::QueryIter::remaining_mut

*Function*

Creates a new separate iterator yielding the same remaining items of the current one.
Advancing the new iterator will not advance the original one, which will resume at the
point it was left at.

This method can be called on iterators over mutable items. However the original iterator
will be borrowed while the new iterator exists and will thus not be usable in that timespan.

# Example

```
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct ComponentA;

fn combinations(mut query: Query<&mut ComponentA>) {
    let mut iter = query.iter_mut();
    while let Some(a) = iter.next() {
        for b in iter.remaining_mut() {
            // Check every combination (a, b)
        }
    }
}
```

```rust
fn remaining_mut(self: & mut Self) -> QueryIter<'s, D, F>
```



## bevy_ecs::query::iter::QueryIter::sort

*Function*

Sorts all query items into a new iterator, using the query lens as a key.

This sort is stable (i.e., does not reorder equal elements).

This uses [`slice::sort`] internally.

Defining the lens works like [`transmute_lens`](crate::system::Query::transmute_lens).
This includes the allowed parameter type changes listed under [allowed transmutes].
However, the lens uses the filter of the original query when present.

The lens needs to be a [`SingleEntityQueryData`] because the current implementation
of query transmutes does not support nested queries.
This restriction may be lifted in the future.

The sort is not cached across system runs.

If the [`QueryData`] does not implement [`IterQueryData`],
then it is not sound to yield multiple items concurrently
and the resulting [`QuerySortedIter`] will not implement [`Iterator`].
To iterate over the items in that case,
use the [`QuerySortedIter::fetch_next()`](crate::query::QuerySortedIter::fetch_next) method,
which ensures only one item is alive at a time.

[allowed transmutes]: crate::system::Query#allowed-transmutes

# Panics

This will panic if `next` has been called on `QueryIter` before, unless the underlying `Query` is empty.

# Examples
```rust
# use bevy_ecs::prelude::*;
# use std::{ops::{Deref, DerefMut}, iter::Sum};
#
# #[derive(Component)]
# struct PartMarker;
#
# #[derive(Component, PartialEq, Eq, PartialOrd, Ord)]
# struct PartIndex(usize);
#
# #[derive(Component, Clone, Copy)]
# struct PartValue(f32);
#
# impl Deref for PartValue {
#     type Target = f32;
#
#     fn deref(&self) -> &Self::Target {
#         &self.0
#     }
# }
#
# #[derive(Component)]
# struct ParentValue(f32);
#
# impl Deref for ParentValue {
#     type Target = f32;
#
#     fn deref(&self) -> &Self::Target {
#         &self.0
#     }
# }
#
# impl DerefMut for ParentValue {
#     fn deref_mut(&mut self) -> &mut Self::Target {
#         &mut self.0
#     }
# }
#
# #[derive(Component, Debug, PartialEq, Eq, PartialOrd, Ord)]
# struct Length(usize);
#
# #[derive(Component, Debug, PartialEq, Eq, PartialOrd, Ord)]
# struct Width(usize);
#
# #[derive(Component, Debug, PartialEq, Eq, PartialOrd, Ord)]
# struct Height(usize);
#
# #[derive(Component, PartialEq, Eq, PartialOrd, Ord)]
# struct ParentEntity(Entity);
#
# #[derive(Component, Clone, Copy)]
# struct ChildPartCount(usize);
#
# impl Deref for ChildPartCount {
#     type Target = usize;
#
#     fn deref(&self) -> &Self::Target {
#         &self.0
#     }
# }
# let mut world = World::new();
// We can ensure that a query always returns in the same order.
fn system_1(query: Query<(Entity, &PartIndex)>) {
    let parts: Vec<(Entity, &PartIndex)> = query.iter().sort::<&PartIndex>().collect();
}

// We can freely rearrange query components in the key.
fn system_2(query: Query<(&Length, &Width, &Height), With<PartMarker>>) {
    for (length, width, height) in query.iter().sort::<(&Height, &Length, &Width)>() {
        println!("height: {height:?}, width: {width:?}, length: {length:?}")
    }
}

// We can sort by Entity without including it in the original Query.
// Here, we match iteration orders between query iterators.
fn system_3(
    part_query: Query<(&PartValue, &ParentEntity)>,
    mut parent_query: Query<(&ChildPartCount, &mut ParentValue)>,
) {
    let part_values = &mut part_query
        .into_iter()
        .sort::<&ParentEntity>()
        .map(|(&value, parent_entity)| *value);

    for (&child_count, mut parent_value) in parent_query.iter_mut().sort::<Entity>() {
        **parent_value = part_values.take(*child_count).sum();
    }
}
#
# let mut schedule = Schedule::default();
# schedule.add_systems((system_1, system_2, system_3));
# schedule.run(&mut world);
```

```rust
fn sort<L>(self: Self) -> QuerySortedIter<'w, 's, D, F, impl Trait>
```



## bevy_ecs::query::iter::QueryIter::sort_by

*Function*

Sorts all query items into a new iterator with a comparator function over the query lens.

This sort is stable (i.e., does not reorder equal elements).

This uses [`slice::sort_by`] internally.

Defining the lens works like [`transmute_lens`](crate::system::Query::transmute_lens).
This includes the allowed parameter type changes listed under [allowed transmutes].
However, the lens uses the filter of the original query when present.

The lens needs to be a [`SingleEntityQueryData`] because the current implementation
of query transmutes does not support nested queries.
This restriction may be lifted in the future.

The sort is not cached across system runs.

If the [`QueryData`] does not implement [`IterQueryData`],
then it is not sound to yield multiple items concurrently
and the resulting [`QuerySortedIter`] will not implement [`Iterator`].
To iterate over the items in that case,
use the [`QuerySortedIter::fetch_next()`](crate::query::QuerySortedIter::fetch_next) method,
which ensures only one item is alive at a time.

[allowed transmutes]: crate::system::Query#allowed-transmutes

# Panics

This will panic if `next` has been called on `QueryIter` before, unless the underlying `Query` is empty.

# Example
```
# use bevy_ecs::prelude::*;
# use std::ops::Deref;
#
# impl Deref for PartValue {
#     type Target = f32;
#
#     fn deref(&self) -> &Self::Target {
#         &self.0
#     }
# }
#
# let mut world = World::new();
#
#[derive(Component)]
struct PartValue(f32);

// We can use a cmp function on components do not implement Ord.
fn system_1(query: Query<&PartValue>) {
    // Sort part values according to `f32::total_comp`.
    let part_values: Vec<&PartValue> = query
        .iter()
        .sort_by::<&PartValue>(|value_1, value_2| value_1.total_cmp(*value_2))
        .collect();
}
#
# let mut schedule = Schedule::default();
# schedule.add_systems((system_1));
# schedule.run(&mut world);
```

```rust
fn sort_by<L, impl FnMut(&L::Item<'_, '_>, &L::Item<'_, '_>) -> Ordering>(self: Self, compare: impl Trait) -> QuerySortedIter<'w, 's, D, F, impl Trait>
```



## bevy_ecs::query::iter::QueryIter::sort_by_cached_key

*Function*

Sort all query items into a new iterator with a key extraction function over the query lens.

This sort is stable (i.e., does not reorder equal elements).

This uses [`slice::sort_by_cached_key`] internally.

Defining the lens works like [`transmute_lens`](crate::system::Query::transmute_lens).
This includes the allowed parameter type changes listed under [allowed transmutes].
However, the lens uses the filter of the original query when present.

The lens needs to be a [`SingleEntityQueryData`] because the current implementation
of query transmutes does not support nested queries.
This restriction may be lifted in the future.

The sort is not cached across system runs.

If the [`QueryData`] does not implement [`IterQueryData`],
then it is not sound to yield multiple items concurrently
and the resulting [`QuerySortedIter`] will not implement [`Iterator`].
To iterate over the items in that case,
use the [`QuerySortedIter::fetch_next()`](crate::query::QuerySortedIter::fetch_next) method,
which ensures only one item is alive at a time.

[allowed transmutes]: crate::system::Query#allowed-transmutes

# Panics

This will panic if `next` has been called on `QueryIter` before, unless the underlying `Query` is empty.

```rust
fn sort_by_cached_key<L, K, impl FnMut(&L::Item<'_, '_>) -> K>(self: Self, f: impl Trait) -> QuerySortedIter<'w, 's, D, F, impl Trait>
```



## bevy_ecs::query::iter::QueryIter::sort_by_key

*Function*

Sorts all query items into a new iterator with a key extraction function over the query lens.

This sort is stable (i.e., does not reorder equal elements).

This uses [`slice::sort_by_key`] internally.

Defining the lens works like [`transmute_lens`](crate::system::Query::transmute_lens).
This includes the allowed parameter type changes listed under [allowed transmutes].
However, the lens uses the filter of the original query when present.

The lens needs to be a [`SingleEntityQueryData`] because the current implementation
of query transmutes does not support nested queries.
This restriction may be lifted in the future.

The sort is not cached across system runs.

If the [`QueryData`] does not implement [`IterQueryData`],
then it is not sound to yield multiple items concurrently
and the resulting [`QuerySortedIter`] will not implement [`Iterator`].
To iterate over the items in that case,
use the [`QuerySortedIter::fetch_next()`](crate::query::QuerySortedIter::fetch_next) method,
which ensures only one item is alive at a time.

[allowed transmutes]: crate::system::Query#allowed-transmutes

# Panics

This will panic if `next` has been called on `QueryIter` before, unless the underlying `Query` is empty.

# Example
```
# use bevy_ecs::prelude::*;
# use std::ops::Deref;
#
# #[derive(Component)]
# struct PartMarker;
#
# impl Deref for PartValue {
#     type Target = f32;
#
#     fn deref(&self) -> &Self::Target {
#         &self.0
#     }
# }
#
# let mut world = World::new();
#
#[derive(Component)]
struct AvailableMarker;

#[derive(Component, PartialEq, Eq, PartialOrd, Ord, Copy, Clone)]
enum Rarity {
  Common,
  Rare,
  Epic,
  Legendary
};

#[derive(Component)]
struct PartValue(f32);

// We can sort with the internals of components that do not implement Ord.
fn system_1(query: Query<(Entity, &PartValue)>) {
    // Sort by the sines of the part values.
    let parts: Vec<(Entity, &PartValue)> = query
        .iter()
        .sort_by_key::<&PartValue, _>(|value| value.sin() as usize)
        .collect();
}

// We can define our own custom comparison functions over an EntityRef.
fn system_2(query: Query<EntityRef, With<PartMarker>>) {
    // Sort by whether parts are available and their rarity.
    // We want the available legendaries to come first, so we reverse the iterator.
    let parts: Vec<EntityRef> = query.iter()
        .sort_by_key::<EntityRef, _>(|entity_ref| {
            (
                entity_ref.contains::<AvailableMarker>(),
                entity_ref.get::<Rarity>().copied()
            )
        })
        .rev()
        .collect();
}
# let mut schedule = Schedule::default();
# schedule.add_systems((system_1, system_2));
# schedule.run(&mut world);
```

```rust
fn sort_by_key<L, K, impl FnMut(&L::Item<'_, '_>) -> K>(self: Self, f: impl Trait) -> QuerySortedIter<'w, 's, D, F, impl Trait>
```



## bevy_ecs::query::iter::QueryIter::sort_unstable

*Function*

Sorts all query items into a new iterator, using the query lens as a key.

This sort is unstable (i.e., may reorder equal elements).

This uses [`slice::sort_unstable`] internally.

Defining the lens works like [`transmute_lens`](crate::system::Query::transmute_lens).
This includes the allowed parameter type changes listed under [allowed transmutes]..
However, the lens uses the filter of the original query when present.

The lens needs to be a [`SingleEntityQueryData`] because the current implementation
of query transmutes does not support nested queries.
This restriction may be lifted in the future.

The sort is not cached across system runs.

If the [`QueryData`] does not implement [`IterQueryData`],
then it is not sound to yield multiple items concurrently
and the resulting [`QuerySortedIter`] will not implement [`Iterator`].
To iterate over the items in that case,
use the [`QuerySortedIter::fetch_next()`](crate::query::QuerySortedIter::fetch_next) method,
which ensures only one item is alive at a time.

[allowed transmutes]: crate::system::Query#allowed-transmutes

# Panics

This will panic if `next` has been called on `QueryIter` before, unless the underlying `Query` is empty.

# Example
```
# use bevy_ecs::prelude::*;
#
# let mut world = World::new();
#
# #[derive(Component)]
# struct PartMarker;
#
#[derive(Component, PartialEq, Eq, PartialOrd, Ord)]
enum Flying {
    Enabled,
    Disabled
};

// We perform an unstable sort by a Component with few values.
fn system_1(query: Query<&Flying, With<PartMarker>>) {
    let part_values: Vec<&Flying> = query.iter().sort_unstable::<&Flying>().collect();
}
#
# let mut schedule = Schedule::default();
# schedule.add_systems((system_1));
# schedule.run(&mut world);
```

```rust
fn sort_unstable<L>(self: Self) -> QuerySortedIter<'w, 's, D, F, impl Trait>
```



## bevy_ecs::query::iter::QueryIter::sort_unstable_by

*Function*

Sorts all query items into a new iterator with a comparator function over the query lens.

This sort is unstable (i.e., may reorder equal elements).

This uses [`slice::sort_unstable_by`] internally.

Defining the lens works like [`transmute_lens`](crate::system::Query::transmute_lens).
This includes the allowed parameter type changes listed under [allowed transmutes].
However, the lens uses the filter of the original query when present.

The lens needs to be a [`SingleEntityQueryData`] because the current implementation
of query transmutes does not support nested queries.
This restriction may be lifted in the future.

The sort is not cached across system runs.

If the [`QueryData`] does not implement [`IterQueryData`],
then it is not sound to yield multiple items concurrently
and the resulting [`QuerySortedIter`] will not implement [`Iterator`].
To iterate over the items in that case,
use the [`QuerySortedIter::fetch_next()`](crate::query::QuerySortedIter::fetch_next) method,
which ensures only one item is alive at a time.

[allowed transmutes]: crate::system::Query#allowed-transmutes

# Panics

This will panic if `next` has been called on `QueryIter` before, unless the underlying `Query` is empty.

```rust
fn sort_unstable_by<L, impl FnMut(&L::Item<'_, '_>, &L::Item<'_, '_>) -> Ordering>(self: Self, compare: impl Trait) -> QuerySortedIter<'w, 's, D, F, impl Trait>
```



## bevy_ecs::query::iter::QueryIter::sort_unstable_by_key

*Function*

Sorts all query items into a new iterator with a key extraction function over the query lens.

This sort is unstable (i.e., may reorder equal elements).

This uses [`slice::sort_unstable_by_key`] internally.

Defining the lens works like [`transmute_lens`](crate::system::Query::transmute_lens).
This includes the allowed parameter type changes listed under [allowed transmutes].
However, the lens uses the filter of the original query when present.

The lens needs to be a [`SingleEntityQueryData`] because the current implementation
of query transmutes does not support nested queries.
This restriction may be lifted in the future.

The sort is not cached across system runs.

If the [`QueryData`] does not implement [`IterQueryData`],
then it is not sound to yield multiple items concurrently
and the resulting [`QuerySortedIter`] will not implement [`Iterator`].
To iterate over the items in that case,
use the [`QuerySortedIter::fetch_next()`](crate::query::QuerySortedIter::fetch_next) method,
which ensures only one item is alive at a time.

[allowed transmutes]: crate::system::Query#allowed-transmutes

# Panics

This will panic if `next` has been called on `QueryIter` before, unless the underlying `Query` is empty.

```rust
fn sort_unstable_by_key<L, K, impl FnMut(&L::Item<'_, '_>) -> K>(self: Self, f: impl Trait) -> QuerySortedIter<'w, 's, D, F, impl Trait>
```



