**bevy_ecs > observer > system_param > On**

# Module: observer::system_param::On

## Contents

**Functions**

- [`propagate`](#propagate) - Enables or disables event propagation, allowing the same event to trigger observers on a chain of different entities.

---

## bevy_ecs::observer::system_param::On::propagate

*Function*

Enables or disables event propagation, allowing the same event to trigger observers on a chain of different entities.

The path an [`EntityEvent`] will propagate along is specified by the [`Traversal`] component defined in [`PropagateEntityTrigger`].

[`EntityEvent`] does not propagate by default. To enable propagation, you must:
+ Enable propagation in [`EntityEvent`] using `#[entity_event(propagate)]`. See [`EntityEvent`] for details.
+ Either call `propagate(true)` in the first observer or in the [`EntityEvent`] derive add `#[entity_event(auto_propagate)]`.

You can prevent an event from propagating further using `propagate(false)`. This will prevent the event from triggering on the next
[`Entity`] in the [`Traversal`], but note that all remaining observers for the _current_ entity will still run.


[`Traversal`]: crate::traversal::Traversal

```rust
fn propagate(self: & mut Self, should_propagate: bool)
```



