**bevy_asset > folder**

# Module: folder

## Contents

**Structs**

- [`LoadedFolder`](#loadedfolder) - A "loaded folder" containing handles for all assets stored in a given [`AssetPath`].

---

## bevy_asset::folder::LoadedFolder

*Struct*

A "loaded folder" containing handles for all assets stored in a given [`AssetPath`].

This is produced by [`AssetServer::load_folder`](crate::prelude::AssetServer::load_folder).

[`AssetPath`]: crate::AssetPath

**Fields:**
- `handles: alloc::vec::Vec<crate::UntypedHandle>` - The handles of all assets stored in the folder.

**Traits:** Asset

**Trait Implementations:**

- **VisitAssetDependencies**
  - `fn visit_dependencies<impl ::core::ops::FnMut(bevy_asset::UntypedAssetId)>(self: &Self, visit: & mut impl Trait)`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`



