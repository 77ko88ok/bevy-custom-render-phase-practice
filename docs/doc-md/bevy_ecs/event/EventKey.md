**bevy_ecs > event > EventKey**

# Module: event::EventKey

## Contents

**Functions**

- [`new`](#new) - Creates a new [`EventKey`] from a [`ComponentId`].

---

## bevy_ecs::event::EventKey::new

*Function*

Creates a new [`EventKey`] from a [`ComponentId`].

Useful for dynamic events not backed by a Rust type. Obtain a
[`ComponentId`] via [`World::register_component_with_descriptor`].

# Safety

The caller must ensure that `component_id` was registered for use as
an event (e.g. via [`World::register_component_with_descriptor`]).
Using an unrelated [`ComponentId`] may cause observers to receive
data with an unexpected layout.

[`World::register_component_with_descriptor`]: crate::world::World::register_component_with_descriptor

```rust
fn new(component_id: ComponentId) -> Self
```



