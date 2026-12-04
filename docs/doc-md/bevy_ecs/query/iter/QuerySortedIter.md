**bevy_ecs > query > iter > QuerySortedIter**

# Module: query::iter::QuerySortedIter

## Contents

**Functions**

- [`fetch_next`](#fetch_next) - Get the next result from the query.

---

## bevy_ecs::query::iter::QuerySortedIter::fetch_next

*Function*

Get the next result from the query.

If the [`QueryData`] does not implement [`IterQueryData`],
then it is not sound to yield multiple items concurrently
and the resulting [`QuerySortedIter`] will not implement [`Iterator`].
In that case, this method can be used to iterate over the items
while ensuring only one is alive at a time.

Most queries do implement [`IterQueryData`],
and can use the ordinary [`Iterator::next`]
method or a `for` loop.

# Example

```
# use bevy_ecs::prelude::*;
# #[derive(Component, Ord, PartialOrd, Eq, PartialEq)]
# struct C;
fn system(mut query: Query<&mut C>) {
    let mut iter = query.iter_mut().sort::<&C>();
    while let Some(mut c) = iter.fetch_next() {
        //
    }
}
# bevy_ecs::system::assert_is_system(system);
```

```rust
fn fetch_next(self: & mut Self) -> Option<<D as >::Item>
```



