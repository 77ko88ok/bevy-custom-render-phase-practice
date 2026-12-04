**bevy_asset > loader_builders**

# Module: loader_builders

## Contents

**Structs**

- [`NestedLoadBuilder`](#nestedloadbuilder) - A builder for loading nested assets inside a [`LoadContext`].

---

## bevy_asset::loader_builders::NestedLoadBuilder

*Struct*

A builder for loading nested assets inside a [`LoadContext`].

**Generic Parameters:**
- 'ctx
- 'builder

**Methods:**

- `fn with_settings<S, impl Fn(&mut S) + Send + Sync + 'static>(self: Self, settings: impl Trait) -> Self` - Use the given `settings` function to override the asset's [`AssetLoader`] settings.
- `fn override_unapproved(self: Self) -> Self` - Loads from unapproved paths are allowed, even if
- `fn load<'a, A, impl Into<AssetPath<'a>>>(self: Self, path: impl Trait) -> Handle<A>` - Loads the provided path as the given type and returns the handle.
- `fn load_erased<'a, impl Into<AssetPath<'a>>>(self: Self, type_id: TypeId, path: impl Trait) -> UntypedHandle` - Loads the provided path as the given type and returns the handle.
- `fn load_untyped<'a, impl Into<AssetPath<'a>>>(self: Self, path: impl Trait) -> Handle<LoadedUntypedAsset>` - Loads the provided path with an unknown type (which is guessed based on the path or meta
- `fn load_value<'a, A, impl Into<AssetPath<'a>>>(self: Self, path: impl Trait) -> Result<LoadedAsset<A>, LoadDirectError>` - Loads the provided path as the given type, returning the loaded data.
- `fn load_erased_value<'a, impl Into<AssetPath<'a>>>(self: Self, type_id: TypeId, path: impl Trait) -> Result<ErasedLoadedAsset, LoadDirectError>` - Loads the provided path as the given type, returning the loaded data.
- `fn load_untyped_value<'a, impl Into<AssetPath<'a>>>(self: Self, path: impl Trait) -> Result<ErasedLoadedAsset, LoadDirectError>` - Loads the provided path with an unknown type (which is guessed based on the path or meta
- `fn load_value_from_reader<'a, A, impl Into<AssetPath<'a>>>(self: Self, path: impl Trait, reader: &'builder  mut dyn Reader) -> Result<LoadedAsset<A>, LoadDirectError>` - Loads the given type from the given `reader`, returning the loaded data.
- `fn load_erased_value_from_reader<'a, impl Into<AssetPath<'a>>>(self: Self, type_id: TypeId, path: impl Trait, reader: &'builder  mut dyn Reader) -> Result<ErasedLoadedAsset, LoadDirectError>` - Loads the given type from the given `reader`, returning the loaded data.
- `fn load_untyped_value_from_reader<'a, impl Into<AssetPath<'a>>>(self: Self, path: impl Trait, reader: &'builder  mut dyn Reader) -> Result<ErasedLoadedAsset, LoadDirectError>` - Loads an asset from the given `reader` with an unknown type (which is guessed based on the



