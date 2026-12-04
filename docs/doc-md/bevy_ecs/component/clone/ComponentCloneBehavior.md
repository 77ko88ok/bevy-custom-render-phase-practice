**bevy_ecs > component > clone > ComponentCloneBehavior**

# Module: component::clone::ComponentCloneBehavior

## Contents

**Functions**

- [`clone`](#clone) - Set clone handler based on `Clone` trait.
- [`global_default_fn`](#global_default_fn) - Returns the "global default"
- [`resolve`](#resolve) - Resolves the [`ComponentCloneBehavior`] to a [`ComponentCloneFn`]. If [`ComponentCloneBehavior::Default`] is

---

## bevy_ecs::component::clone::ComponentCloneBehavior::clone

*Function*

Set clone handler based on `Clone` trait.

If set as a handler for a component that is not the same as the one used to create this handler, it will panic.

```rust
fn clone<C>() -> Self
```



## bevy_ecs::component::clone::ComponentCloneBehavior::global_default_fn

*Function*

Returns the "global default"

```rust
fn global_default_fn() -> ComponentCloneFn
```



## bevy_ecs::component::clone::ComponentCloneBehavior::resolve

*Function*

Resolves the [`ComponentCloneBehavior`] to a [`ComponentCloneFn`]. If [`ComponentCloneBehavior::Default`] is
specified, the given `default` function will be used.

```rust
fn resolve(self: &Self, default: ComponentCloneFn) -> ComponentCloneFn
```



