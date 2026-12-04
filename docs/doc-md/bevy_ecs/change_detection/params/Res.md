**bevy_ecs > change_detection > params > Res**

# Module: change_detection::params::Res

## Contents

**Functions**

- [`into_inner`](#into_inner) - Due to lifetime limitations of the `Deref` trait, this method can be used to obtain a

---

## bevy_ecs::change_detection::params::Res::into_inner

*Function*

Due to lifetime limitations of the `Deref` trait, this method can be used to obtain a
reference of the [`Resource`] with a lifetime bound to `'w` instead of the lifetime of the
struct itself.

```rust
fn into_inner(self: Self) -> &'w T
```



