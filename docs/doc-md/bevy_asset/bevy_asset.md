**bevy_asset**

# Module: bevy_asset

## Contents

**Modules**

- [`asset_changed`](#asset_changed) - Defines the [`AssetChanged`] query filter.
- [`io`](#io) - Readers and writers for byte streams that represent assets.
- [`meta`](#meta) - Handle asset metadata.
- [`prelude`](#prelude) - The asset prelude.
- [`processor`](#processor) - Asset processing in Bevy is a framework for automatically transforming artist-authored assets into the format that best suits the needs of your particular game.
- [`saver`](#saver) - Tools to save processed [`Asset`]s to a byte format that can then be written with [`AssetWriter`].
- [`transformer`](#transformer) - Tools to transform an [`Asset`] into an asset of a different type.

**Macros**

- [`embedded_asset`](#embedded_asset) - Creates a new `embedded` asset by embedding the bytes of the given path into the current binary
- [`embedded_path`](#embedded_path) - Returns the [`Path`] for a given `embedded` asset.
- [`load_embedded_asset`](#load_embedded_asset) - Load an [embedded asset](crate::embedded_asset).
- [`load_internal_asset`](#load_internal_asset) - Loads an "internal" asset by embedding the string stored in the given `path_str` and associates it with the given handle.
- [`load_internal_binary_asset`](#load_internal_binary_asset) - Loads an "internal" binary asset by embedding the bytes stored in the given `path_str` and associates it with the given handle.
- [`uuid_handle`](#uuid_handle) - Creates a [`Handle`] from a string literal containing a UUID.
- [`weak_handle`](#weak_handle)

**Structs**

- [`AssetEventSystems`](#asseteventsystems) - A system set where events accumulated in [`Assets`] are applied to the [`AssetEvent`] [`Messages`] resource.
- [`AssetPlugin`](#assetplugin) - Provides "asset" loading and processing functionality. An [`Asset`] is a "runtime value" that is loaded from an [`AssetSource`],
- [`AssetTrackingSystems`](#assettrackingsystems) - A system set that holds all "track asset" operations.

**Enums**

- [`AssetMetaCheck`](#assetmetacheck) - Configures how / if meta files will be checked. If an asset's meta file is not checked, the default meta for the asset
- [`AssetMode`](#assetmode) - Controls whether or not assets are pre-processed before being loaded.
- [`UnapprovedPathMode`](#unapprovedpathmode) - Determines how to react to attempts to load assets not inside the approved folders.

**Traits**

- [`AsAssetId`](#asassetid) - A trait for components that can be used as asset identifiers, e.g. handle wrappers.
- [`Asset`](#asset) - Declares that this type is an asset,
- [`AssetApp`](#assetapp) - Adds asset-related builder methods to [`App`].
- [`VisitAssetDependencies`](#visitassetdependencies) - This trait defines how to visit the dependencies of an asset.

---

## bevy_asset::AsAssetId

*Trait*

A trait for components that can be used as asset identifiers, e.g. handle wrappers.

**Methods:**

- `Asset`: The underlying asset type.
- `as_asset_id`: Retrieves the asset id from this component.



## bevy_asset::Asset

*Trait*

Declares that this type is an asset,
which can be loaded and managed by the [`AssetServer`] and stored in [`Assets`] collections.

Generally, assets are large, complex, and/or expensive to load from disk, and are often authored by artists or designers.

[`TypePath`] is largely used for diagnostic purposes, and should almost always be implemented by deriving [`Reflect`] on your type.
[`VisitAssetDependencies`] is used to track asset dependencies, and an implementation is automatically generated when deriving [`Asset`].



## bevy_asset::AssetApp

*Trait*

Adds asset-related builder methods to [`App`].

**Methods:**

- `register_asset_loader`: Registers the given `loader` in the [`App`]'s [`AssetServer`].
- `register_asset_processor`: Registers the given `processor` in the [`App`]'s [`AssetProcessor`].
- `register_asset_source`: Registers the given [`AssetSourceBuilder`] with the given `id`.
- `set_default_asset_processor`: Sets the default asset processor for the given `extension`.
- `init_asset_loader`: Initializes the given loader in the [`App`]'s [`AssetServer`].
- `init_asset`: Initializes the given [`Asset`] in the [`App`] by:
- `register_asset_reflect`: Registers the asset type `T` using `[App::register]`,
- `preregister_asset_loader`: Preregisters a loader for the given extensions, that will block asset loads until a real loader



## bevy_asset::AssetEventSystems

*Struct*

A system set where events accumulated in [`Assets`] are applied to the [`AssetEvent`] [`Messages`] resource.

[`Messages`]: bevy_ecs::message::Messages

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_asset::AssetMetaCheck

*Enum*

Configures how / if meta files will be checked. If an asset's meta file is not checked, the default meta for the asset
will be used.

**Variants:**
- `Always` - Always check if assets have meta files. If the meta does not exist, the default meta will be used.
- `Paths(bevy_platform::collections::HashSet<AssetPath<'static>>)` - Only look up meta files for the provided paths. The default meta will be used for any paths not contained in this set.
- `Never` - Never check if assets have meta files and always use the default meta. If meta files exist, they will be ignored and the default meta will be used.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_asset::AssetMode

*Enum*

Controls whether or not assets are pre-processed before being loaded.

This setting is controlled by setting [`AssetPlugin::mode`].

When building on web, asset preprocessing can cause problems due to the lack of filesystem access.
See [bevy#10157](https://github.com/bevyengine/bevy/issues/10157) for context.

**Variants:**
- `Unprocessed` - Loads assets from their [`AssetSource`]'s default [`AssetReader`] without any "preprocessing".
- `Processed` - Assets will be "pre-processed". This enables assets to be imported / converted / optimized ahead of time.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_asset::AssetPlugin

*Struct*

Provides "asset" loading and processing functionality. An [`Asset`] is a "runtime value" that is loaded from an [`AssetSource`],
which can be something like a filesystem, a network, etc.

Supports flexible "modes", such as [`AssetMode::Processed`] and
[`AssetMode::Unprocessed`] that enable using the asset workflow that best suits your project.

[`AssetSource`]: io::AssetSource

**Fields:**
- `file_path: alloc::String` - The default file path to use (relative to the project root) for unprocessed assets.
- `processed_file_path: alloc::String` - The default file path to use (relative to the project root) for processed assets.
- `watch_for_changes_override: Option<bool>` - If set, will override the default "watch for changes" setting. By default "watch for changes" will be `false` unless
- `use_asset_processor_override: Option<bool>` - If set, will override the default "use asset processor" setting. By default "use asset
- `mode: AssetMode` - The [`AssetMode`] to use for this server.
- `meta_check: AssetMetaCheck` - How/If asset meta files should be checked.
- `unapproved_path_mode: UnapprovedPathMode` - How to handle load requests of files that are outside the approved directories.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_asset::AssetTrackingSystems

*Struct*

A system set that holds all "track asset" operations.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_asset::UnapprovedPathMode

*Enum*

Determines how to react to attempts to load assets not inside the approved folders.

Approved folders are [`AssetPlugin::file_path`] and the folder of each
[`AssetSource`](io::AssetSource). Subfolders within these folders are also valid.

It is strongly discouraged to use [`Allow`](UnapprovedPathMode::Allow) if your
app will include scripts or modding support, as it could allow arbitrary file
access for malicious code.

The default value is [`Forbid`](UnapprovedPathMode::Forbid).

See [`AssetPath::is_unapproved`](crate::AssetPath::is_unapproved)

**Variants:**
- `Allow` - Unapproved asset loading is allowed. This is strongly discouraged.
- `Deny` - Fails to load any asset that is unapproved, unless [`LoadBuilder::override_unapproved`] is
- `Forbid` - Fails to load any asset that is unapproved.

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_asset::VisitAssetDependencies

*Trait*

This trait defines how to visit the dependencies of an asset.
For example, a 3D model might require both textures and meshes to be loaded.

Note that this trait is automatically implemented when deriving [`Asset`].

**Methods:**

- `visit_dependencies`: Apply the `visit` closure to every asset dependency.



## Module: asset_changed

Defines the [`AssetChanged`] query filter.

Like [`Changed`](bevy_ecs::prelude::Changed), but for [`Asset`]s,
and triggers whenever the handle or the underlying asset changes.



## bevy_asset::embedded_asset

*Declarative Macro*

Creates a new `embedded` asset by embedding the bytes of the given path into the current binary
and registering those bytes with the `embedded` [`AssetSource`](crate::io::AssetSource).

This accepts the current [`App`] as the first parameter and a path `&str` (relative to the current file) as the second.

By default this will generate an [`AssetPath`] using the following rules:

1. Search for the first `$crate_name/src/` in the path and trim to the path past that point.
2. Re-add the current `$crate_name` to the front of the path

For example, consider the following file structure in the theoretical `bevy_rock` crate, which provides a Bevy [`Plugin`](bevy_app::Plugin)
that renders fancy rocks for scenes.

```text
bevy_rock
├── src
│   ├── render
│   │   ├── rock.wgsl
│   │   └── mod.rs
│   └── lib.rs
└── Cargo.toml
```

`rock.wgsl` is a WGSL shader asset that the `bevy_rock` plugin author wants to bundle with their crate. They invoke the following
in `bevy_rock/src/render/mod.rs`:

`embedded_asset!(app, "rock.wgsl")`

`rock.wgsl` can now be loaded by the [`AssetServer`] as follows:

```no_run
# use bevy_asset::{Asset, AssetServer, load_embedded_asset};
# use bevy_reflect::TypePath;
# let asset_server: AssetServer = panic!();
# #[derive(Asset, TypePath)]
# struct Shader;
// If we are loading the shader in the same module we used `embedded_asset!`:
let shader = load_embedded_asset!(&asset_server, "rock.wgsl");
# let _: bevy_asset::Handle<Shader> = shader;

// If the goal is to expose the asset **to the end user**:
let shader = asset_server.load::<Shader>("embedded://bevy_rock/render/rock.wgsl");
```

Some things to note in the path:
1. The non-default `embedded://` [`AssetSource`](crate::io::AssetSource)
2. `src` is trimmed from the path

The default behavior also works for cargo workspaces. Pretend the `bevy_rock` crate now exists in a larger workspace in
`$SOME_WORKSPACE/crates/bevy_rock`. The asset path would remain the same, because [`embedded_asset!`] searches for the
_first instance_ of `bevy_rock/src` in the path.

For most "standard crate structures" the default works just fine. But for some niche cases (such as cargo examples),
the `src` path will not be present. You can override this behavior by adding it as the second argument to [`embedded_asset!`]:

`embedded_asset!(app, "/examples/rock_stuff/", "rock.wgsl")`

When there are three arguments, the second argument will replace the default `/src/` value. Note that these two are
equivalent:

`embedded_asset!(app, "rock.wgsl")`
`embedded_asset!(app, "/src/", "rock.wgsl")`

This macro uses the [`include_bytes`] macro internally and _will not_ reallocate the bytes.
Generally the [`AssetPath`] generated will be predictable, but if your asset isn't
available for some reason, you can use the [`embedded_path!`] macro to debug.

Hot-reloading `embedded` assets is supported. Just enable the `embedded_watcher` cargo feature.

[`AssetPath`]: crate::AssetPath
[`embedded_asset!`]: crate::embedded_asset
[`embedded_path!`]: crate::embedded_path

```rust
macro_rules! embedded_asset {
    ($app: expr, $path: expr) => { ... };
    ($app: expr, $source_path: expr, $path: expr) => { ... };
}
```



## bevy_asset::embedded_path

*Declarative Macro*

Returns the [`Path`] for a given `embedded` asset.
This is used internally by [`embedded_asset!`] and can be used to get a [`Path`]
that matches the [`AssetPath`](crate::AssetPath) used by that asset.

[`embedded_asset!`]: crate::embedded_asset

```rust
macro_rules! embedded_path {
    ($path_str: expr) => { ... };
    ($source_path: expr, $path_str: expr) => { ... };
}
```



## Module: io

Readers and writers for byte streams that represent assets.

These are implemented for a variety of backends.
See the submodules for details on those.



## bevy_asset::load_embedded_asset

*Declarative Macro*

Load an [embedded asset](crate::embedded_asset).

This is useful if the embedded asset in question is not publicly exposed, but
you need to use it internally.

# Syntax

This macro takes two arguments and an optional third one:
1. The asset source. It may be `AssetServer`, `World` or `App`.
2. The path to the asset to embed, as a string literal.
3. Optionally, a closure of the same type as in
   [`LoadBuilder::with_settings`](crate::LoadBuilder::with_settings). Consider explicitly typing
   the closure argument in case of type error.

# Usage

The advantage compared to using directly [`AssetServer::load`] is:
- This also accepts [`World`] and [`App`] arguments.
- This uses the exact same path as `embedded_asset!`, so you can keep it
  consistent.

As a rule of thumb:
- If the asset in used in the same module as it is declared using `embedded_asset!`,
  use this macro.
- Otherwise, use `AssetServer::load`.

```rust
macro_rules! load_embedded_asset {
    (@get: $path: literal, $provider: expr) => { ... };
    ($provider: expr, $path: literal, $settings: expr) => { ... };
    ($provider: expr, $path: literal) => { ... };
}
```



## bevy_asset::load_internal_asset

*Declarative Macro*

Loads an "internal" asset by embedding the string stored in the given `path_str` and associates it with the given handle.

```rust
macro_rules! load_internal_asset {
    ($app: ident, $handle: expr, $path_str: expr, $loader: expr) => { ... };
    ($app: ident, $handle: ident, $path_str: expr, $loader: expr $(, $param:expr)+) => { ... };
}
```



## bevy_asset::load_internal_binary_asset

*Declarative Macro*

Loads an "internal" binary asset by embedding the bytes stored in the given `path_str` and associates it with the given handle.

```rust
macro_rules! load_internal_binary_asset {
    ($app: ident, $handle: expr, $path_str: expr, $loader: expr) => { ... };
}
```



## Module: meta

Handle asset metadata.
Asset metadata informs how an [`Asset`] should be handled by the asset system.

It is primarily used by [asset processing](crate::processor).

Asset metadata is generally stored as a `.meta` file next to the asset,
but this may differ per asset storage backend.



## Module: prelude

The asset prelude.

This includes the most common types in this crate, re-exported for your convenience.



## Module: processor

Asset processing in Bevy is a framework for automatically transforming artist-authored assets into the format that best suits the needs of your particular game.

You can think of the asset processing system as a "build system" for assets.
When an artist adds a new asset to the project or an asset is changed (assuming asset hot reloading is enabled), the asset processing system will automatically perform the specified processing steps on the asset.
This can include things like creating lightmaps for baked lighting, compressing a `.wav` file to an `.ogg`, or generating mipmaps for a texture.

Its core values are:

1. Automatic: new and changed assets should be ready to use in-game without requiring any manual conversion or cleanup steps.
2. Configurable: every game has its own needs, and a high level of transparency and control is required.
3. Lossless: the original asset should always be preserved, ensuring artists can make changes later.
4. Deterministic: performing the same processing steps on the same asset should (generally) produce the exact same result. In cases where this doesn't make sense (steps that involve a degree of randomness or uncertainty), the results across runs should be "acceptably similar", as they will be generated once for a given set of inputs and cached.

Taken together, this means that the original asset plus the processing steps should be enough to regenerate the final asset.
While it may be possible to manually edit the final asset, this should be discouraged.
Final post-processed assets should generally not be version-controlled, except to save developer time when recomputing heavy asset processing steps.

# Usage

Asset processing can be enabled or disabled in [`AssetPlugin`](crate::AssetPlugin) by setting the [`AssetMode`](crate::AssetMode).\
Enable Bevy's `file_watcher` feature to automatically watch for changes to assets and reprocess them.

To register a new asset processor, use [`AssetProcessor::register_processor`].
To set the default asset processor for a given extension, use [`AssetProcessor::set_default_processor`].
In most cases, these methods will be called directly on [`App`](bevy_app::App) using the [`AssetApp`](crate::AssetApp) extension trait.

If a default asset processor is set, assets with a matching extension will be processed using that processor before loading.

For an end-to-end example, check out the examples in the [`examples/asset/processing`](https://github.com/bevyengine/bevy/tree/latest/examples/asset/processing) directory of the Bevy repository.

 # Defining asset processors

Bevy provides two different ways to define new asset processors:

- [`LoadTransformAndSave`] + [`AssetTransformer`](crate::transformer::AssetTransformer): a high-level API for loading, transforming, and saving assets.
- [`Process`]: a flexible low-level API for processing assets in arbitrary ways.

In most cases, [`LoadTransformAndSave`] should be sufficient.



## Module: saver

Tools to save processed [`Asset`]s to a byte format that can then be written with [`AssetWriter`].

See [`AssetSaver`] for details.

[`AssetWriter`]: crate::io::AssetWriter



## Module: transformer

Tools to transform an [`Asset`] into an asset of a different type.

This module is generally used in conjunction with [`asset processing`](crate::processor).

See [`AssetTransformer`] for details.



## bevy_asset::uuid_handle

*Declarative Macro*

Creates a [`Handle`] from a string literal containing a UUID.

# Examples

```
# use bevy_asset::{Handle, uuid_handle};
# type Image = ();
const IMAGE: Handle<Image> = uuid_handle!("1347c9b7-c46a-48e7-b7b8-023a354b7cac");
```

```rust
macro_rules! uuid_handle {
    ($uuid:expr) => { ... };
}
```



## bevy_asset::weak_handle

*Declarative Macro*

```rust
macro_rules! weak_handle {
    ($uuid:expr) => { ... };
}
```



