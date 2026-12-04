**bevy_ecs > component > register > ComponentsQueuedRegistrator**

# Module: component::register::ComponentsQueuedRegistrator

## Contents

**Functions**

- [`queue_register_component`](#queue_register_component) - This is a queued version of [`ComponentsRegistrator::register_component`].

---

## bevy_ecs::component::register::ComponentsQueuedRegistrator::queue_register_component

*Function*

This is a queued version of [`ComponentsRegistrator::register_component`].
This will reserve an id and queue the registration.
These registrations will be carried out at the next opportunity.

If this has already been registered or queued, this returns the previous [`ComponentId`].

# Note

Technically speaking, the returned [`ComponentId`] is not valid, but it will become valid later.
See type level docs for details.

```rust
fn queue_register_component<T>(self: &Self) -> ComponentId
```



