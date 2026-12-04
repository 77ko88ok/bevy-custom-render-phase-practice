**bevy_ecs > change_detection > params > ContiguousRef**

# Module: change_detection::params::ContiguousRef

## Contents

**Functions**

- [`split`](#split) - Splits [`ContiguousRef`] into it's inner data types.

---

## bevy_ecs::change_detection::params::ContiguousRef::split

*Function*

Splits [`ContiguousRef`] into it's inner data types.

```rust
fn split(this: Self) -> (&'w [T], ContiguousComponentTicksRef<'w>)
```



