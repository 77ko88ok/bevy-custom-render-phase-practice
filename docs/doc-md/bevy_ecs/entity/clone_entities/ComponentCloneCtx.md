**bevy_ecs > entity > clone_entities > ComponentCloneCtx**

# Module: entity::clone_entities::ComponentCloneCtx

## Contents

**Functions**

- [`write_target_component`](#write_target_component) - Writes component data to target entity.

---

## bevy_ecs::entity::clone_entities::ComponentCloneCtx::write_target_component

*Function*

Writes component data to target entity.

# Panics
This will panic if:
- Component has already been written once.
- Component being written is not registered in the world.
- `ComponentId` of component being written does not match expected `ComponentId`.

```rust
fn write_target_component<C>(self: & mut Self, component: C)
```



