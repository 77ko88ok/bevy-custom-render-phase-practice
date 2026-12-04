**bevy_asset > io > memory**

# Module: io::memory

## Contents

**Structs**

- [`Data`](#data) - Asset data stored in a [`Dir`].
- [`Dir`](#dir) - A clone-able (internally [`Arc`]-ed), thread-safe in-memory filesystem.
- [`DirStream`](#dirstream) - A struct for iteration over subdirectory and asset paths of a [`Dir`].
- [`MemoryAssetReader`](#memoryassetreader) - In-memory [`AssetReader`] implementation.
- [`MemoryAssetWriter`](#memoryassetwriter) - In-memory [`AssetWriter`] implementation.

**Enums**

- [`Value`](#value) - Stores either an allocated vec of bytes or a static array of bytes.

---

## bevy_asset::io::memory::Data

*Struct*

Asset data stored in a [`Dir`].

**Methods:**

- `fn path(self: &Self) -> &Path` - The path that this data was written to.
- `fn value(self: &Self) -> &[u8]` - The value in bytes that was written here.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_asset::io::memory::Dir

*Struct*

A clone-able (internally [`Arc`]-ed), thread-safe in-memory filesystem.

This was built for [`MemoryAssetReader`] and is primarily used by unit tests
and by the [`embedded`] backend.

[`embedded`]: crate::io::embedded

**Tuple Struct**: `()`

**Methods:**

- `fn new(path: PathBuf) -> Self` - Creates a new [`Dir`] for the given `path`.
- `fn insert_asset_text(self: &Self, path: &Path, asset: &str)` - Inserts textual data as an asset, at the `path` relative to this `Dir`.
- `fn insert_meta_text(self: &Self, path: &Path, asset: &str)` - Inserts textual data as asset metadata, at the `path` relative to this `Dir`.
- `fn insert_asset<impl Into<Value>>(self: &Self, path: &Path, value: impl Trait)` - Inserts a [`Vec`] of bytes or a `'static` array of bytes as an asset,
- `fn remove_asset(self: &Self, path: &Path) -> Option<Data>` - Removes the stored asset at `path`.
- `fn insert_meta<impl Into<Value>>(self: &Self, path: &Path, value: impl Trait)` - Inserts a [`Vec`] of bytes or a `'static` array of bytes as asset metadata,
- `fn remove_metadata(self: &Self, path: &Path) -> Option<Data>` - Removes the stored metadata at `path`.
- `fn get_or_insert_dir(self: &Self, path: &Path) -> Dir` - Returns the `Dir` representing `path` relative to this `Dir`,
- `fn remove_dir(self: &Self, path: &Path) -> Option<Dir>` - Removes the dir at `path`.
- `fn get_dir(self: &Self, path: &Path) -> Option<Dir>` - Returns the `Dir` representing `path` relative to this `Dir`, if it exists.
- `fn get_asset(self: &Self, path: &Path) -> Option<Data>` - Returns the asset stored at `path` relative to this `Dir`, if it exists.
- `fn get_metadata(self: &Self, path: &Path) -> Option<Data>` - Returns the asset metadata stored at `path` relative to this `Dir`, if it exists.
- `fn path(self: &Self) -> PathBuf` - Returns the path represented by this `Dir`.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_asset::io::memory::DirStream

*Struct*

A struct for iteration over subdirectory and asset paths of a [`Dir`].
It will return full pathnames.

**Trait Implementations:**

- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, _cx: & mut core::task::Context) -> Poll<Option<<Self as >::Item>>`



## bevy_asset::io::memory::MemoryAssetReader

*Struct*

In-memory [`AssetReader`] implementation.

This is primarily used by unit tests and the [`embedded`](super::embedded) backend.

**Fields:**
- `root: Dir` - The root of the in-memory filesystem backing this asset reader.

**Trait Implementations:**

- **AssetReader**
  - `fn read<'a>(self: &'a Self, path: &'a Path) -> Result<impl Trait, AssetReaderError>`
  - `fn read_meta<'a>(self: &'a Self, path: &'a Path) -> Result<impl Trait, AssetReaderError>`
  - `fn read_directory<'a>(self: &'a Self, path: &'a Path) -> Result<Box<PathStream>, AssetReaderError>`
  - `fn is_directory<'a>(self: &'a Self, path: &'a Path) -> Result<bool, AssetReaderError>`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_asset::io::memory::MemoryAssetWriter

*Struct*

In-memory [`AssetWriter`] implementation.

This is primarily used by unit tests and the [`embedded`](super::embedded) backend.

**Fields:**
- `root: Dir` - The root of the in-memory filesystem backing this asset writer.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **AssetWriter**
  - `fn write<'a>(self: &'a Self, path: &'a Path) -> Result<Box<super::Writer>, AssetWriterError>`
  - `fn write_meta<'a>(self: &'a Self, path: &'a Path) -> Result<Box<super::Writer>, AssetWriterError>`
  - `fn remove<'a>(self: &'a Self, path: &'a Path) -> Result<(), AssetWriterError>`
  - `fn remove_meta<'a>(self: &'a Self, path: &'a Path) -> Result<(), AssetWriterError>`
  - `fn rename<'a>(self: &'a Self, old_path: &'a Path, new_path: &'a Path) -> Result<(), AssetWriterError>`
  - `fn rename_meta<'a>(self: &'a Self, old_path: &'a Path, new_path: &'a Path) -> Result<(), AssetWriterError>`
  - `fn create_directory<'a>(self: &'a Self, path: &'a Path) -> Result<(), AssetWriterError>`
  - `fn remove_directory<'a>(self: &'a Self, path: &'a Path) -> Result<(), AssetWriterError>`
  - `fn remove_empty_directory<'a>(self: &'a Self, path: &'a Path) -> Result<(), AssetWriterError>`
  - `fn remove_assets_in_directory<'a>(self: &'a Self, path: &'a Path) -> Result<(), AssetWriterError>`
- **Default**
  - `fn default() -> Self`



## bevy_asset::io::memory::Value

*Enum*

Stores either an allocated vec of bytes or a static array of bytes.

**Variants:**
- `Vec(alloc::sync::Arc<alloc::vec::Vec<u8>>)`
- `Static(&'static [u8])`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: &'static [u8]) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(value: &'static [u8; N]) -> Self`
- **From**
  - `fn from(value: Vec<u8>) -> Self`



