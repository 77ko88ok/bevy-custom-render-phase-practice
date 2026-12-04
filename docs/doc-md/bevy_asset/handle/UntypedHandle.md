**bevy_asset > handle > UntypedHandle**

# Module: handle::UntypedHandle

## Contents

**Functions**

- [`typed`](#typed) - Converts to a typed Handle. This will panic if the internal [`TypeId`] does not match the given asset type `A`

---

## bevy_asset::handle::UntypedHandle::typed

*Function*

Converts to a typed Handle. This will panic if the internal [`TypeId`] does not match the given asset type `A`

```rust
fn typed<A>(self: Self) -> Handle<A>
```



