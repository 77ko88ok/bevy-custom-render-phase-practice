**bevy_ecs > system > system_registry > SystemHandleTemplate**

# Module: system::system_registry::SystemHandleTemplate

## Contents

**Functions**

- [`value`](#value) - This will create a new [`SystemHandleTemplate`] for the given `system` value.

---

## bevy_ecs::system::system_registry::SystemHandleTemplate::value

*Function*

This will create a new [`SystemHandleTemplate`] for the given `system` value.
This makes it possible to define systems "inline" in templates / scenes
that produce a [`SystemId`].

```rust
fn value<M, impl IntoSystem<I, O, M>>(system: impl Trait) -> Self
```



