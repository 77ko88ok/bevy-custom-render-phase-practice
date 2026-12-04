**bevy_ecs > query > iter > QueryManyUniqueIter**

# Module: query::iter::QueryManyUniqueIter

## Contents

**Functions**

- [`matched`](#matched) - Creates an iterator which skips entities that don't match the query.
- [`unwrapped`](#unwrapped) - Creates an iterator which calls [`Result::unwrap`] on each element.

---

## bevy_ecs::query::iter::QueryManyUniqueIter::matched

*Function*

Creates an iterator which skips entities that don't match the query.

```rust
fn matched(self: Self) -> QueryManyMatchedIter<Self>
```



## bevy_ecs::query::iter::QueryManyUniqueIter::unwrapped

*Function*

Creates an iterator which calls [`Result::unwrap`] on each element.

```rust
fn unwrapped(self: Self) -> QueryManyUnwrappedIter<Self>
```



