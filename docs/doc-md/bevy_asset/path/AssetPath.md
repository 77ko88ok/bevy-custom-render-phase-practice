**bevy_asset > path > AssetPath**

# Module: path::AssetPath

## Contents

**Functions**

- [`into_owned`](#into_owned) - Converts this into an "owned" value. If internally a value is borrowed, it will be cloned into an "owned [`Arc`]".
- [`is_unapproved`](#is_unapproved) - Returns `true` if this [`AssetPath`] points to a file that is
- [`label`](#label) - Gets the "sub-asset label".
- [`parse`](#parse) - Creates a new [`AssetPath`] from a string in the asset path format:
- [`path`](#path) - Gets the path to the asset in the "virtual filesystem".
- [`resolve`](#resolve) - Resolves an [`AssetPath`] relative to `self`.
- [`resolve_embed`](#resolve_embed) - Resolves an [`AssetPath`] relative to `self` using embedded (RFC 1808) semantics.
- [`resolve_embed_str`](#resolve_embed_str) - Parses `path` as an [`AssetPath`], then resolves it relative to `self` using embedded
- [`resolve_str`](#resolve_str) - Parses `path` as an [`AssetPath`], then resolves it relative to `self`.
- [`source`](#source) - Gets the "asset source", if one was defined. If none was defined, the default source
- [`try_parse`](#try_parse) - Creates a new [`AssetPath`] from a string in the asset path format:

---

## bevy_asset::path::AssetPath::into_owned

*Function*

Converts this into an "owned" value. If internally a value is borrowed, it will be cloned into an "owned [`Arc`]".
If internally a value is a static reference, the static reference will be used unchanged.
If internally a value is an "owned [`Arc`]", it will remain unchanged.

[`Arc`]: alloc::sync::Arc

```rust
fn into_owned(self: Self) -> AssetPath<'static>
```



## bevy_asset::path::AssetPath::is_unapproved

*Function*

Returns `true` if this [`AssetPath`] points to a file that is
outside of its [`AssetSource`](crate::io::AssetSource) folder.

## Example
```
# use bevy_asset::AssetPath;
// Inside the default AssetSource.
let path = AssetPath::parse("thingy.png");
assert!( ! path.is_unapproved());
let path = AssetPath::parse("gui/thingy.png");
assert!( ! path.is_unapproved());

// Inside a different AssetSource.
let path = AssetPath::parse("embedded://thingy.png");
assert!( ! path.is_unapproved());

// Exits the `AssetSource`s directory.
let path = AssetPath::parse("../thingy.png");
assert!(path.is_unapproved());
let path = AssetPath::parse("folder/../../thingy.png");
assert!(path.is_unapproved());

// This references the linux root directory.
let path = AssetPath::parse("/home/thingy.png");
assert!(path.is_unapproved());
```

```rust
fn is_unapproved(self: &Self) -> bool
```



## bevy_asset::path::AssetPath::label

*Function*

Gets the "sub-asset label".

```rust
fn label(self: &Self) -> Option<&str>
```



## bevy_asset::path::AssetPath::parse

*Function*

Creates a new [`AssetPath`] from a string in the asset path format:
* An asset at the root: `"scene.gltf"`
* An asset nested in some folders: `"some/path/scene.gltf"`
* An asset with a "label": `"some/path/scene.gltf#Mesh0"`
* An asset with a custom "source": `"custom://some/path/scene.gltf#Mesh0"`

Prefer [`From<'static str>`] for static strings, as this will prevent allocations
and reference counting for [`AssetPath::into_owned`].

# Panics
Panics if the asset path is in an invalid format. Use [`AssetPath::try_parse`] for a fallible variant

```rust
fn parse(asset_path: &'a str) -> AssetPath<'a>
```



## bevy_asset::path::AssetPath::path

*Function*

Gets the path to the asset in the "virtual filesystem".

```rust
fn path(self: &Self) -> &Path
```



## bevy_asset::path::AssetPath::resolve

*Function*

Resolves an [`AssetPath`] relative to `self`.

Semantics:
- If `path` is label-only (default source, empty path, label set), replace `self`'s label.
- If `path` begins with `/`, treat it as rooted at the asset-source root (not the filesystem).
- If `path` has an explicit source (`name://...`), it replaces the base source.
- Relative segments are concatenated and normalized (`.`/`..` removal), preserving extra `..` if the base underflows.

```
# use bevy_asset::AssetPath;
let base = AssetPath::parse("a/b");
assert_eq!(base.resolve(&AssetPath::parse("c")), AssetPath::parse("a/b/c"));
assert_eq!(base.resolve(&AssetPath::parse("./c")), AssetPath::parse("a/b/c"));
assert_eq!(base.resolve(&AssetPath::parse("../c")), AssetPath::parse("a/c"));
assert_eq!(base.resolve(&AssetPath::parse("c.png")), AssetPath::parse("a/b/c.png"));
assert_eq!(base.resolve(&AssetPath::parse("/c")), AssetPath::parse("c"));
assert_eq!(AssetPath::parse("a/b.png").resolve(&AssetPath::parse("#c")), AssetPath::parse("a/b.png#c"));
assert_eq!(AssetPath::parse("a/b.png#c").resolve(&AssetPath::parse("#d")), AssetPath::parse("a/b.png#d"));
```

See also [`AssetPath::resolve_str`].

```rust
fn resolve(self: &Self, path: &AssetPath) -> AssetPath<'static>
```



## bevy_asset::path::AssetPath::resolve_embed

*Function*

Resolves an [`AssetPath`] relative to `self` using embedded (RFC 1808) semantics.

Semantics:
- Remove the "file portion" of the base before concatenation (unless the base ends with `/`).
- Otherwise identical to [`AssetPath::resolve`].

```
# use bevy_asset::AssetPath;
let base = AssetPath::parse("a/b");
assert_eq!(base.resolve_embed(&AssetPath::parse("c")), AssetPath::parse("a/c"));
assert_eq!(base.resolve_embed(&AssetPath::parse("./c")), AssetPath::parse("a/c"));
assert_eq!(base.resolve_embed(&AssetPath::parse("../c")), AssetPath::parse("c"));
assert_eq!(base.resolve_embed(&AssetPath::parse("c.png")), AssetPath::parse("a/c.png"));
assert_eq!(base.resolve_embed(&AssetPath::parse("/c")), AssetPath::parse("c"));
assert_eq!(AssetPath::parse("a/b.png").resolve_embed(&AssetPath::parse("#c")), AssetPath::parse("a/b.png#c"));
assert_eq!(AssetPath::parse("a/b.png#c").resolve_embed(&AssetPath::parse("#d")), AssetPath::parse("a/b.png#d"));
```

See also [`AssetPath::resolve_embed_str`].

```rust
fn resolve_embed(self: &Self, path: &AssetPath) -> AssetPath<'static>
```



## bevy_asset::path::AssetPath::resolve_embed_str

*Function*

Parses `path` as an [`AssetPath`], then resolves it relative to `self` using embedded
(RFC 1808) semantics.

Returns an error if parsing fails.

For more details, see [`AssetPath::resolve_embed`].

```rust
fn resolve_embed_str(self: &Self, path: &str) -> Result<AssetPath<'static>, ParseAssetPathError>
```



## bevy_asset::path::AssetPath::resolve_str

*Function*

Parses `path` as an [`AssetPath`], then resolves it relative to `self`.

Returns an error if parsing fails.

For more details, see [`AssetPath::resolve`].

```rust
fn resolve_str(self: &Self, path: &str) -> Result<AssetPath<'static>, ParseAssetPathError>
```



## bevy_asset::path::AssetPath::source

*Function*

Gets the "asset source", if one was defined. If none was defined, the default source
will be used.

```rust
fn source(self: &Self) -> &AssetSourceId
```



## bevy_asset::path::AssetPath::try_parse

*Function*

Creates a new [`AssetPath`] from a string in the asset path format:
* An asset at the root: `"scene.gltf"`
* An asset nested in some folders: `"some/path/scene.gltf"`
* An asset with a "label": `"some/path/scene.gltf#Mesh0"`
* An asset with a custom "source": `"custom://some/path/scene.gltf#Mesh0"`

Prefer [`From<'static str>`] for static strings, as this will prevent allocations
and reference counting for [`AssetPath::into_owned`].

This will return a [`ParseAssetPathError`] if `asset_path` is in an invalid format.

```rust
fn try_parse(asset_path: &'a str) -> Result<AssetPath<'a>, ParseAssetPathError>
```



