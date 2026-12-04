**bevy_asset > reflect > ReflectAsset**

# Module: reflect::ReflectAsset

## Contents

**Functions**

- [`add`](#add) - Equivalent of [`Assets::add`]
- [`get`](#get) - Equivalent of [`Assets::get`]
- [`remove`](#remove) - Equivalent of [`Assets::remove`]

---

## bevy_asset::reflect::ReflectAsset::add

*Function*

Equivalent of [`Assets::add`]

```rust
fn add(self: &Self, world: & mut World, value: &dyn PartialReflect) -> UntypedHandle
```



## bevy_asset::reflect::ReflectAsset::get

*Function*

Equivalent of [`Assets::get`]

```rust
fn get<'w, impl Into<UntypedAssetId>>(self: &Self, world: &'w World, asset_id: impl Trait) -> Option<&'w dyn Reflect>
```



## bevy_asset::reflect::ReflectAsset::remove

*Function*

Equivalent of [`Assets::remove`]

```rust
fn remove<impl Into<UntypedAssetId>>(self: &Self, world: & mut World, asset_id: impl Trait) -> Option<Box<dyn Reflect>>
```



