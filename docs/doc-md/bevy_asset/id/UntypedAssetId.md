**bevy_asset > id > UntypedAssetId**

# Module: id::UntypedAssetId

## Contents

**Functions**

- [`typed_debug_checked`](#typed_debug_checked) - Converts this to a "typed" [`AssetId`]. When compiled in debug-mode it will check to see if the stored type

---

## bevy_asset::id::UntypedAssetId::typed_debug_checked

*Function*

Converts this to a "typed" [`AssetId`]. When compiled in debug-mode it will check to see if the stored type
matches the target `A` [`Asset`] type. When compiled in release-mode, this check will be skipped.

# Panics

Panics if compiled in debug mode and the [`TypeId`] of `A` does not match the stored [`TypeId`].

```rust
fn typed_debug_checked<A>(self: Self) -> AssetId<A>
```



