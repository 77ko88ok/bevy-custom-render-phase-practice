**bevy_asset > handle > HandleTemplate**

# Module: handle::HandleTemplate

## Contents

**Functions**

- [`value`](#value) - This will create a new [`HandleTemplate`] for the given `asset` value. This makes it possible

---

## bevy_asset::handle::HandleTemplate::value

*Function*

This will create a new [`HandleTemplate`] for the given `asset` value. This makes it possible
to define assets "inline" in templates / scenes that produce a [`Handle`].

This supports [`Into`]
to automatically convert values that can become `A`.

```rust
fn value<impl Into<T>>(value: impl Trait) -> Self
```



