**bevy_ecs > query > par_iter > QueryContiguousParIter**

# Module: query::par_iter::QueryContiguousParIter

## Contents

**Functions**

- [`for_each`](#for_each) - Runs `func` on each contiguous chunk of query results in parallel.

---

## bevy_ecs::query::par_iter::QueryContiguousParIter::for_each

*Function*

Runs `func` on each contiguous chunk of query results in parallel.

# Panics
If the [`ComputeTaskPool`] is not initialized. If using this from a
query that is being initialized and run from the ECS scheduler, this
should never panic.

[`ComputeTaskPool`]: bevy_tasks::ComputeTaskPool

```rust
fn for_each<impl Fn(D::Contiguous<'w, 's>) + Send + Sync + Clone>(self: Self, func: impl Trait)
```



