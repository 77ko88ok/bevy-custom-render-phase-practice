**bevy_ecs > message > mut_iterators > MessageMutParIter**

# Module: message::mut_iterators::MessageMutParIter

## Contents

**Functions**

- [`for_each`](#for_each) - Runs the provided closure for each unread message in parallel.

---

## bevy_ecs::message::mut_iterators::MessageMutParIter::for_each

*Function*

Runs the provided closure for each unread message in parallel.

Unlike normal iteration, the message order is not guaranteed in any form.

# Panics
If the [`ComputeTaskPool`] is not initialized. If using this from a message reader that is being
initialized and run from the ECS scheduler, this should never panic.

[`ComputeTaskPool`]: bevy_tasks::ComputeTaskPool

```rust
fn for_each<FN>(self: Self, func: FN)
```



