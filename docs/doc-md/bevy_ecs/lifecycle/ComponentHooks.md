**bevy_ecs > lifecycle > ComponentHooks**

# Module: lifecycle::ComponentHooks

## Contents

**Functions**

- [`on_add`](#on_add) - Register a [`ComponentHook`] that will be run when this component is added to an entity.
- [`on_despawn`](#on_despawn) - Register a [`ComponentHook`] that will be run for each component on an entity when it is despawned.
- [`on_discard`](#on_discard) - Register a [`ComponentHook`] that will be run when this component is about to be dropped,
- [`on_insert`](#on_insert) - Register a [`ComponentHook`] that will be run when this component is added (with `.insert`)
- [`on_remove`](#on_remove) - Register a [`ComponentHook`] that will be run when this component is removed from an entity.

---

## bevy_ecs::lifecycle::ComponentHooks::on_add

*Function*

Register a [`ComponentHook`] that will be run when this component is added to an entity.
An `on_add` hook will always run before `on_insert` hooks. Spawning an entity counts as
adding all of its components.

# Panics

Will panic if the component already has an `on_add` hook

```rust
fn on_add(self: & mut Self, hook: ComponentHook) -> & mut Self
```



## bevy_ecs::lifecycle::ComponentHooks::on_despawn

*Function*

Register a [`ComponentHook`] that will be run for each component on an entity when it is despawned.

# Panics

Will panic if the component already has an `on_despawn` hook

```rust
fn on_despawn(self: & mut Self, hook: ComponentHook) -> & mut Self
```



## bevy_ecs::lifecycle::ComponentHooks::on_discard

*Function*

Register a [`ComponentHook`] that will be run when this component is about to be dropped,
such as being replaced (with `.insert`) or removed.

If this component is inserted onto an entity that already has it, this hook will run before the value is replaced,
allowing access to the previous data just before it is dropped.
This hook does *not* run if the entity did not already have this component.

An `on_discard` hook always runs before any `on_remove` hooks (if the component is being removed from the entity).

# Warning

The hook won't run if the component is already present and is only mutated, such as in a system via a query.
As a result, this needs to be combined with immutable components to serve as a mechanism for reliably updating indexes and other caches.

# Panics

Will panic if the component already has an `on_discard` hook

```rust
fn on_discard(self: & mut Self, hook: ComponentHook) -> & mut Self
```



## bevy_ecs::lifecycle::ComponentHooks::on_insert

*Function*

Register a [`ComponentHook`] that will be run when this component is added (with `.insert`)
or replaced.

An `on_insert` hook always runs after any `on_add` hooks (if the entity didn't already have the component).

# Warning

The hook won't run if the component is already present and is only mutated, such as in a system via a query.
As a result, this needs to be combined with immutable components to serve as a mechanism for reliably updating indexes and other caches.

# Panics

Will panic if the component already has an `on_insert` hook

```rust
fn on_insert(self: & mut Self, hook: ComponentHook) -> & mut Self
```



## bevy_ecs::lifecycle::ComponentHooks::on_remove

*Function*

Register a [`ComponentHook`] that will be run when this component is removed from an entity.
Despawning an entity counts as removing all of its components.

# Panics

Will panic if the component already has an `on_remove` hook

```rust
fn on_remove(self: & mut Self, hook: ComponentHook) -> & mut Self
```



