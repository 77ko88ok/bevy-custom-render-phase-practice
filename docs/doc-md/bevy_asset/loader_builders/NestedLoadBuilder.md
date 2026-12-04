**bevy_asset > loader_builders > NestedLoadBuilder**

# Module: loader_builders::NestedLoadBuilder

## Contents

**Functions**

- [`load_erased_value`](#load_erased_value) - Loads the provided path as the given type, returning the loaded data.
- [`load_untyped_value`](#load_untyped_value) - Loads the provided path with an unknown type (which is guessed based on the path or meta
- [`load_value`](#load_value) - Loads the provided path as the given type, returning the loaded data.

---

## bevy_asset::loader_builders::NestedLoadBuilder::load_erased_value

*Function*

Loads the provided path as the given type, returning the loaded data.

This load is async and therefore needs to be awaited before returning the loaded data.

```rust
fn load_erased_value<'a, impl Into<AssetPath<'a>>>(self: Self, type_id: TypeId, path: impl Trait) -> Result<ErasedLoadedAsset, LoadDirectError>
```



## bevy_asset::loader_builders::NestedLoadBuilder::load_untyped_value

*Function*

Loads the provided path with an unknown type (which is guessed based on the path or meta
file), returning the loaded data.

This load is async and therefore needs to be awaited before returning the loaded data.

```rust
fn load_untyped_value<'a, impl Into<AssetPath<'a>>>(self: Self, path: impl Trait) -> Result<ErasedLoadedAsset, LoadDirectError>
```



## bevy_asset::loader_builders::NestedLoadBuilder::load_value

*Function*

Loads the provided path as the given type, returning the loaded data.

This load is async and therefore needs to be awaited before returning the loaded data.

```rust
fn load_value<'a, A, impl Into<AssetPath<'a>>>(self: Self, path: impl Trait) -> Result<LoadedAsset<A>, LoadDirectError>
```



