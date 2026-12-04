**bevy_ecs > query > iter > QueryManyIter**

# Module: query::iter::QueryManyIter

## Contents

**Functions**

- [`fetch_next`](#fetch_next) - Get the next result from the query
- [`matched`](#matched) - Creates an iterator which skips entities that don't match the query.
- [`unwrapped`](#unwrapped) - Creates an iterator which calls [`Result::unwrap`] on each element.

---

## bevy_ecs::query::iter::QueryManyIter::fetch_next

*Function*

Get the next result from the query

```rust
fn fetch_next(self: & mut Self) -> Option<Result<<D as >::Item, QueryEntityError>>
```



## bevy_ecs::query::iter::QueryManyIter::matched

*Function*

Creates an iterator which skips entities that don't match the query.

```rust
fn matched(self: Self) -> QueryManyMatchedIter<Self>
```



## bevy_ecs::query::iter::QueryManyIter::unwrapped

*Function*

Creates an iterator which calls [`Result::unwrap`] on each element.

```rust
fn unwrapped(self: Self) -> QueryManyUnwrappedIter<Self>
```



