**bevy_asset > path**

# Module: path

## Contents

**Structs**

- [`AssetPath`](#assetpath) - Represents a path to an asset in a "virtual filesystem".

**Enums**

- [`ParseAssetPathError`](#parseassetpatherror) - An error that occurs when parsing a string type to create an [`AssetPath`] fails, such as during [`AssetPath::parse`].

---

## bevy_asset::path::AssetPath

*Struct*

Represents a path to an asset in a "virtual filesystem".

Asset paths consist of three main parts:
* [`AssetPath::source`]: The name of the [`AssetSource`](crate::io::AssetSource) to load the asset from.
  This is optional. If one is not set the default source will be used (which is the `assets` folder by default).
* [`AssetPath::path`]: The "virtual filesystem path" pointing to an asset source file.
* [`AssetPath::label`]: An optional "named sub asset". When assets are loaded, they are
  allowed to load "sub assets" of any type, which are identified by a named "label".

Asset paths are generally constructed (and visualized) as strings:

```no_run
# use bevy_asset::{Asset, AssetServer, Handle};
# use bevy_reflect::TypePath;
#
# #[derive(Asset, TypePath, Default)]
# struct Mesh;
#
# #[derive(Asset, TypePath, Default)]
# struct Scene;
#
# let asset_server: AssetServer = panic!();
// This loads the `my_scene.scn` base asset from the default asset source.
let scene: Handle<Scene> = asset_server.load("my_scene.scn");

// This loads the `PlayerMesh` labeled asset from the `my_scene.scn` base asset in the default asset source.
let mesh: Handle<Mesh> = asset_server.load("my_scene.scn#PlayerMesh");

// This loads the `my_scene.scn` base asset from a custom 'remote' asset source.
let scene: Handle<Scene> = asset_server.load("remote://my_scene.scn");
```

[`AssetPath`] implements [`From`] for `&'static str`, `&'static Path`, and `&'a String`,
which allows us to optimize the static cases.
This means that the common case of `asset_server.load("my_scene.scn")` when it creates and
clones internal owned [`AssetPaths`](AssetPath).
This also means that you should use [`AssetPath::parse`] in cases where `&str` is the explicit type.

**Generic Parameters:**
- 'a

**Methods:**

- `fn parse(asset_path: &'a str) -> AssetPath<'a>` - Creates a new [`AssetPath`] from a string in the asset path format:
- `fn try_parse(asset_path: &'a str) -> Result<AssetPath<'a>, ParseAssetPathError>` - Creates a new [`AssetPath`] from a string in the asset path format:
- `fn from_path_buf(path_buf: PathBuf) -> AssetPath<'a>` - Creates a new [`AssetPath`] from a [`PathBuf`].
- `fn from_path(path: &'a Path) -> AssetPath<'a>` - Creates a new [`AssetPath`] from a [`Path`].
- `fn source(self: &Self) -> &AssetSourceId` - Gets the "asset source", if one was defined. If none was defined, the default source
- `fn label(self: &Self) -> Option<&str>` - Gets the "sub-asset label".
- `fn label_cow(self: &Self) -> Option<CowArc<'a, str>>` - Gets the "sub-asset label".
- `fn path(self: &Self) -> &Path` - Gets the path to the asset in the "virtual filesystem".
- `fn without_label(self: &Self) -> AssetPath` - Gets the path to the asset in the "virtual filesystem" without a label (if a label is currently set).
- `fn remove_label(self: & mut Self)` - Removes a "sub-asset label" from this [`AssetPath`], if one was set.
- `fn take_label(self: & mut Self) -> Option<CowArc<'a, str>>` - Takes the "sub-asset label" from this [`AssetPath`], if one was set.
- `fn with_label<impl Into<CowArc<'a, str>>>(self: Self, label: impl Trait) -> AssetPath<'a>` - Returns this asset path with the given label. This will replace the previous
- `fn with_source<impl Into<AssetSourceId<'a>>>(self: Self, source: impl Trait) -> AssetPath<'a>` - Returns this asset path with the given asset source. This will replace the previous asset
- `fn parent(self: &Self) -> Option<AssetPath<'a>>` - Returns an [`AssetPath`] for the parent folder of this path, if there is a parent folder in the path.
- `fn into_owned(self: Self) -> AssetPath<'static>` - Converts this into an "owned" value. If internally a value is borrowed, it will be cloned into an "owned [`Arc`]".
- `fn clone_owned(self: &Self) -> AssetPath<'static>` - Clones this into an "owned" value. If internally a value is borrowed, it will be cloned into an "owned [`Arc`]".
- `fn resolve(self: &Self, path: &AssetPath) -> AssetPath<'static>` - Resolves an [`AssetPath`] relative to `self`.
- `fn resolve_embed(self: &Self, path: &AssetPath) -> AssetPath<'static>` - Resolves an [`AssetPath`] relative to `self` using embedded (RFC 1808) semantics.
- `fn resolve_str(self: &Self, path: &str) -> Result<AssetPath<'static>, ParseAssetPathError>` - Parses `path` as an [`AssetPath`], then resolves it relative to `self`.
- `fn resolve_embed_str(self: &Self, path: &str) -> Result<AssetPath<'static>, ParseAssetPathError>` - Parses `path` as an [`AssetPath`], then resolves it relative to `self` using embedded
- `fn get_full_extension(self: &Self) -> Option<&str>` - Returns the full extension (including multiple '.' values).
- `fn get_extension(self: &Self) -> Option<&str>` - Returns the extension, excluding multiple `.` values.
- `fn is_unapproved(self: &Self) -> bool` - Returns `true` if this [`AssetPath`] points to a file that is

**Traits:** Eq

**Trait Implementations:**

- **From**
  - `fn from(path: PathBuf) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn to_dynamic(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>, bevy_reflect::ReflectCloneError>`
  - `fn try_apply(self: & mut Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_hash(self: &Self) -> ::core::option::Option<u64>`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **From**
  - `fn from(asset_path: String) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(value: &'a AssetPath<'b>) -> Self`
- **Default**
  - `fn default() -> Self`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **From**
  - `fn from(asset_path: &'static str) -> Self`
- **From**
  - `fn from(path: &'static Path) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **From**
  - `fn from(asset_path: &'a String) -> Self`



## bevy_asset::path::ParseAssetPathError

*Enum*

An error that occurs when parsing a string type to create an [`AssetPath`] fails, such as during [`AssetPath::parse`].

**Variants:**
- `InvalidSourceSyntax` - Error that occurs when the [`AssetPath::source`] section of a path string contains the [`AssetPath::label`] delimiter `#`. E.g. `bad#source://file.test`.
- `InvalidLabelSyntax` - Error that occurs when the [`AssetPath::label`] section of a path string contains the [`AssetPath::source`] delimiter `://`. E.g. `source://file.test#bad://label`.
- `MissingSource` - Error that occurs when a path string has an [`AssetPath::source`] delimiter `://` with no characters preceding it. E.g. `://file.test`.
- `MissingLabel` - Error that occurs when a path string has an [`AssetPath::label`] delimiter `#` with no characters succeeding it. E.g. `file.test#`

**Traits:** Eq, Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



