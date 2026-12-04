**bevy_asset > io > file**

# Module: io::file

## Contents

**Structs**

- [`FileAssetReader`](#fileassetreader) - I/O implementation for the local filesystem.
- [`FileAssetWriter`](#fileassetwriter) - A writer for the local filesystem.

---

## bevy_asset::io::file::FileAssetReader

*Struct*

I/O implementation for the local filesystem.

This asset I/O is fully featured but it's not available on `android` and `wasm` targets.

**Methods:**

- `fn new<P>(path: P) -> Self` - Creates a new `FileAssetIo` at a path relative to the executable's directory, optionally
- `fn get_base_path() -> PathBuf` - Returns the base path of the assets directory, which is normally the executable's parent
- `fn root_path(self: &Self) -> &PathBuf` - Returns the root directory where assets are loaded from.

**Trait Implementations:**

- **AssetReader**
  - `fn read<'a>(self: &'a Self, path: &'a Path) -> Result<impl Trait, AssetReaderError>`
  - `fn read_meta<'a>(self: &'a Self, path: &'a Path) -> Result<impl Trait, AssetReaderError>`
  - `fn read_directory<'a>(self: &'a Self, path: &'a Path) -> Result<Box<PathStream>, AssetReaderError>`
  - `fn is_directory<'a>(self: &'a Self, path: &'a Path) -> Result<bool, AssetReaderError>`



## bevy_asset::io::file::FileAssetWriter

*Struct*

A writer for the local filesystem.

**Methods:**

- `fn new<P>(path: P, create_root: bool) -> Self` - Creates a new [`FileAssetWriter`] at a path relative to the executable's directory, optionally

**Trait Implementations:**

- **AssetWriter**
  - `fn write<'a>(self: &'a Self, path: &'a Path) -> Result<Box<Writer>, AssetWriterError>`
  - `fn write_meta<'a>(self: &'a Self, path: &'a Path) -> Result<Box<Writer>, AssetWriterError>`
  - `fn remove<'a>(self: &'a Self, path: &'a Path) -> Result<(), AssetWriterError>`
  - `fn remove_meta<'a>(self: &'a Self, path: &'a Path) -> Result<(), AssetWriterError>`
  - `fn rename<'a>(self: &'a Self, old_path: &'a Path, new_path: &'a Path) -> Result<(), AssetWriterError>`
  - `fn rename_meta<'a>(self: &'a Self, old_path: &'a Path, new_path: &'a Path) -> Result<(), AssetWriterError>`
  - `fn create_directory<'a>(self: &'a Self, path: &'a Path) -> Result<(), AssetWriterError>`
  - `fn remove_directory<'a>(self: &'a Self, path: &'a Path) -> Result<(), AssetWriterError>`
  - `fn remove_empty_directory<'a>(self: &'a Self, path: &'a Path) -> Result<(), AssetWriterError>`
  - `fn remove_assets_in_directory<'a>(self: &'a Self, path: &'a Path) -> Result<(), AssetWriterError>`



