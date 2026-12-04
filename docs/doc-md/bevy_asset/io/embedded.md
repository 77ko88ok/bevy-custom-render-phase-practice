**bevy_asset > io > embedded**

# Module: io::embedded

## Contents

**Structs**

- [`EmbeddedAssetRegistry`](#embeddedassetregistry) - A [`Resource`] that manages "rust source files" in a virtual in memory [`Dir`], which is intended

**Traits**

- [`GetAssetServer`](#getassetserver) - Trait for the [`load_embedded_asset!`] macro, to access [`AssetServer`]

**Constants**

- [`EMBEDDED`](#embedded) - The name of the `embedded` [`AssetSource`](crate::io::AssetSource),

---

## bevy_asset::io::embedded::EMBEDDED

*Constant*: `&str`

The name of the `embedded` [`AssetSource`](crate::io::AssetSource),
as stored in the [`AssetSourceBuilders`] resource.



## bevy_asset::io::embedded::EmbeddedAssetRegistry

*Struct*

A [`Resource`] that manages "rust source files" in a virtual in memory [`Dir`], which is intended
to be shared with a [`MemoryAssetReader`].
Generally this should not be interacted with directly. The [`embedded_asset!`] macro will populate this.

[`embedded_asset!`]: crate::embedded_asset

**Methods:**

- `fn insert_asset<impl Into<Value>>(self: &Self, full_path: PathBuf, asset_path: &Path, value: impl Trait)` - Inserts a new asset. `full_path` is the full path (as [`file`] would return for that file, if it was capable of
- `fn insert_meta<impl Into<Value>>(self: &Self, full_path: &Path, asset_path: &Path, value: impl Trait)` - Inserts new asset metadata. `full_path` is the full path (as [`file`] would return for that file, if it was capable of
- `fn remove_asset(self: &Self, full_path: &Path) -> Option<super::memory::Data>` - Removes an asset stored using `full_path` (the full path as [`file`] would return for that file, if it was capable of
- `fn register_source(self: &Self, sources: & mut AssetSourceBuilders)` - Registers the [`EMBEDDED`] [`AssetSource`](crate::io::AssetSource) with the given [`AssetSourceBuilders`].

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_asset::io::embedded::GetAssetServer

*Trait*

Trait for the [`load_embedded_asset!`] macro, to access [`AssetServer`]
from arbitrary things.

[`load_embedded_asset!`]: crate::load_embedded_asset

**Methods:**

- `get_asset_server`: Return a reference to the relevant [`AssetServer`].



