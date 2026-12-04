**bevy_asset > io**

# Module: io

## Contents

**Modules**

- [`embedded`](#embedded) - Support for embedded assets, which are assets that are included inside the application executable
- [`file`](#file) - A backend for [`Asset`] storage in the local filesystem.
- [`memory`](#memory) - In-memory [`Asset`] storage backend.
- [`processor_gated`](#processor_gated) - Tools for waiting for the [`AssetProcessor`] before loading an [`Asset`].

**Structs**

- [`ReaderNotSeekableError`](#readernotseekableerror) - Error returned by [`Reader::seekable`] when the reader implementation does not support [`AsyncSeek`] behavior.
- [`SliceReader`](#slicereader) - An [`AsyncRead`] implementation capable of reading a [`&[u8]`].
- [`VecReader`](#vecreader) - An [`AsyncRead`] implementation capable of reading a [`Vec<u8>`].

**Enums**

- [`AssetReaderError`](#assetreadererror) - Errors that occur while loading assets.
- [`AssetSourceEvent`](#assetsourceevent) - An "asset source change event" that occurs whenever asset (or asset metadata) is created/added/removed
- [`AssetWriterError`](#assetwritererror) - Errors that occur while loading assets.

**Traits**

- [`AssetReader`](#assetreader) - Performs read operations on an asset storage. [`AssetReader`] exposes a "virtual filesystem"
- [`AssetReaderFuture`](#assetreaderfuture) - A future that returns a value or an [`AssetReaderError`]
- [`AssetWatcher`](#assetwatcher) - A handle to an "asset watcher" process, that will listen for and emit [`AssetSourceEvent`] values for as long as
- [`AssetWriter`](#assetwriter) - Performs write operations on an asset storage. [`AssetWriter`] exposes a "virtual filesystem"
- [`ErasedAssetReader`](#erasedassetreader) - Equivalent to an [`AssetReader`] but using boxed futures, necessary eg. when using a `dyn AssetReader`,
- [`ErasedAssetWriter`](#erasedassetwriter) - Equivalent to an [`AssetWriter`] but using boxed futures, necessary eg. when using a `dyn AssetWriter`,
- [`Reader`](#reader) - A type returned from [`AssetReader::read`], which is used to read the contents of a file
- [`SeekableReader`](#seekablereader) - A [`Reader`] that also has [`AsyncSeek`] functionality.

**Constants**

- [`STACK_FUTURE_SIZE`](#stack_future_size) - The maximum size of a future returned from [`Reader::read_to_end`].

**Type Aliases**

- [`PathStream`](#pathstream) - A convenience type for a stream of pathnames plus the traits it needs to satisfy.
- [`Writer`](#writer) - A convenience type for an [`AsyncWrite`] object plus the traits it needs to satisfy.

---

## bevy_asset::io::AssetReader

*Trait*

Performs read operations on an asset storage. [`AssetReader`] exposes a "virtual filesystem"
API, where asset bytes and asset metadata bytes are both stored and accessible for a given
`path`. This trait is not object safe, if needed use a dyn [`ErasedAssetReader`] instead.

This trait defines asset-agnostic mechanisms to read bytes from a storage system.
For the per-asset-type saving/loading logic, see [`AssetSaver`](crate::saver::AssetSaver) and [`AssetLoader`](crate::loader::AssetLoader).

For a complementary version of this trait that can write assets to storage, see [`AssetWriter`].

**Methods:**

- `read`: Returns a future to load the full file data at the provided path.
- `read_meta`: Returns a future to load the full file data at the provided path.
- `read_directory`: Returns an iterator of directory entry names at the provided path.
- `is_directory`: Returns true if the provided path points to a directory.
- `read_meta_bytes`: Reads asset metadata bytes at the given `path` into a [`Vec<u8>`]. This is a convenience



## bevy_asset::io::AssetReaderError

*Enum*

Errors that occur while loading assets.

**Variants:**
- `NotFound(std::PathBuf)` - Path not found.
- `Io(alloc::sync::Arc<std::io::Error>)` - Encountered an I/O error while loading an asset.
- `HttpError(u16)` - The HTTP request completed but returned an unhandled [HTTP response status code](https://developer.mozilla.org/en-US/docs/Web/HTTP/Status).

**Traits:** Eq, Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool` - Equality comparison for `AssetReaderError::Io` is not full (only through `ErrorKind` of inner error)
- **From**
  - `fn from(value: std::io::Error) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_asset::io::AssetReaderFuture

*Trait*

A future that returns a value or an [`AssetReaderError`]

**Methods:**

- `Value`



## bevy_asset::io::AssetSourceEvent

*Enum*

An "asset source change event" that occurs whenever asset (or asset metadata) is created/added/removed

**Variants:**
- `AddedAsset(std::PathBuf)` - An asset at this path was added.
- `ModifiedAsset(std::PathBuf)` - An asset at this path was modified.
- `RemovedAsset(std::PathBuf)` - An asset at this path was removed.
- `RenamedAsset{ old: std::PathBuf, new: std::PathBuf }` - An asset at this path was renamed.
- `AddedMeta(std::PathBuf)` - Asset metadata at this path was added.
- `ModifiedMeta(std::PathBuf)` - Asset metadata at this path was modified.
- `RemovedMeta(std::PathBuf)` - Asset metadata at this path was removed.
- `RenamedMeta{ old: std::PathBuf, new: std::PathBuf }` - Asset metadata at this path was renamed.
- `AddedFolder(std::PathBuf)` - A folder at the given path was added.
- `RemovedFolder(std::PathBuf)` - A folder at the given path was removed.
- `RenamedFolder{ old: std::PathBuf, new: std::PathBuf }` - A folder at the given path was renamed.
- `RemovedUnknown{ path: std::PathBuf, is_meta: bool }` - Something of unknown type was removed. It is the job of the event handler to determine the type.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_asset::io::AssetWatcher

*Trait*

A handle to an "asset watcher" process, that will listen for and emit [`AssetSourceEvent`] values for as long as
[`AssetWatcher`] has not been dropped.



## bevy_asset::io::AssetWriter

*Trait*

Performs write operations on an asset storage. [`AssetWriter`] exposes a "virtual filesystem"
API, where asset bytes and asset metadata bytes are both stored and accessible for a given
`path`. This trait is not object safe, if needed use a dyn [`ErasedAssetWriter`] instead.

This trait defines asset-agnostic mechanisms to write bytes to a storage system.
For the per-asset-type saving/loading logic, see [`AssetSaver`](crate::saver::AssetSaver) and [`AssetLoader`](crate::loader::AssetLoader).

For a complementary version of this trait that can read assets from storage, see [`AssetReader`].

**Methods:**

- `write`: Writes the full asset bytes at the provided path.
- `write_meta`: Writes the full asset meta bytes at the provided path.
- `remove`: Removes the asset stored at the given path.
- `remove_meta`: Removes the asset meta stored at the given path.
- `rename`: Renames the asset at `old_path` to `new_path`
- `rename_meta`: Renames the asset meta for the asset at `old_path` to `new_path`.
- `create_directory`: Creates a directory at the given path, including all parent directories if they do not
- `remove_directory`: Removes the directory at the given path, including all assets _and_ directories in that directory.
- `remove_empty_directory`: Removes the directory at the given path, but only if it is completely empty. This will return an error if the
- `remove_assets_in_directory`: Removes all assets (and directories) in this directory, resulting in an empty directory.
- `write_bytes`: Writes the asset `bytes` to the given `path`.
- `write_meta_bytes`: Writes the asset meta `bytes` to the given `path`.



## bevy_asset::io::AssetWriterError

*Enum*

Errors that occur while loading assets.

**Variants:**
- `Io(std::io::Error)` - Encountered an I/O error while loading an asset.

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: std::io::Error) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_asset::io::ErasedAssetReader

*Trait*

Equivalent to an [`AssetReader`] but using boxed futures, necessary eg. when using a `dyn AssetReader`,
as [`AssetReader`] isn't currently object safe.

**Methods:**

- `read`: Returns a future to load the full file data at the provided path.
- `read_meta`: Returns a future to load the full file data at the provided path.
- `read_directory`: Returns an iterator of directory entry names at the provided path.
- `is_directory`: Returns true if the provided path points to a directory.
- `read_meta_bytes`: Reads asset metadata bytes at the given `path` into a [`Vec<u8>`]. This is a convenience



## bevy_asset::io::ErasedAssetWriter

*Trait*

Equivalent to an [`AssetWriter`] but using boxed futures, necessary eg. when using a `dyn AssetWriter`,
as [`AssetWriter`] isn't currently object safe.

**Methods:**

- `write`: Writes the full asset bytes at the provided path.
- `write_meta`: Writes the full asset meta bytes at the provided path.
- `remove`: Removes the asset stored at the given path.
- `remove_meta`: Removes the asset meta stored at the given path.
- `rename`: Renames the asset at `old_path` to `new_path`
- `rename_meta`: Renames the asset meta for the asset at `old_path` to `new_path`.
- `create_directory`: Creates a directory at the given path, including all parent directories if they do not
- `remove_directory`: Removes the directory at the given path, including all assets _and_ directories in that directory.
- `remove_empty_directory`: Removes the directory at the given path, but only if it is completely empty. This will return an error if the
- `remove_assets_in_directory`: Removes all assets (and directories) in this directory, resulting in an empty directory.
- `write_bytes`: Writes the asset `bytes` to the given `path`.
- `write_meta_bytes`: Writes the asset meta `bytes` to the given `path`.



## bevy_asset::io::PathStream

*Type Alias*: `dyn Stream`

A convenience type for a stream of pathnames plus the traits it needs to satisfy.



## bevy_asset::io::Reader

*Trait*

A type returned from [`AssetReader::read`], which is used to read the contents of a file
(or virtual file) corresponding to an asset.

This is essentially a trait alias for types implementing [`AsyncRead`] and [`AsyncSeek`].
The only reason a blanket implementation is not provided for applicable types is to allow
implementors to override the provided implementation of [`Reader::read_to_end`].

**Methods:**

- `read_to_end`: Reads the entire contents of this reader and appends them to a vec.
- `seekable`: Casts this [`Reader`] as a [`SeekableReader`], which layers on [`AsyncSeek`] functionality.



## bevy_asset::io::ReaderNotSeekableError

*Struct*

Error returned by [`Reader::seekable`] when the reader implementation does not support [`AsyncSeek`] behavior.

**Unit Struct**

**Traits:** Error, Copy

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_asset::io::STACK_FUTURE_SIZE

*Constant*: `usize`

The maximum size of a future returned from [`Reader::read_to_end`].
This is large enough to fit ten references.



## bevy_asset::io::SeekableReader

*Trait*

A [`Reader`] that also has [`AsyncSeek`] functionality.
See [`Reader::seekable`] for details.



## bevy_asset::io::SliceReader

*Struct*

An [`AsyncRead`] implementation capable of reading a [`&[u8]`].

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(bytes: &'a [u8]) -> Self` - Create a new [`SliceReader`] for `bytes`.

**Trait Implementations:**

- **Reader**
  - `fn read_to_end<'a>(self: &'a  mut Self, buf: &'a  mut Vec<u8>) -> StackFuture<'a, std::io::Result<usize>, STACK_FUTURE_SIZE>`
  - `fn seekable(self: & mut Self) -> Result<& mut dyn SeekableReader, ReaderNotSeekableError>`
- **AsyncRead**
  - `fn poll_read(self: Pin<& mut Self>, _cx: & mut Context, buf: & mut [u8]) -> Poll<std::io::Result<usize>>`
- **AsyncSeek**
  - `fn poll_seek(self: Pin<& mut Self>, _cx: & mut Context, pos: SeekFrom) -> Poll<std::io::Result<u64>>`



## bevy_asset::io::VecReader

*Struct*

An [`AsyncRead`] implementation capable of reading a [`Vec<u8>`].

**Fields:**
- `bytes: alloc::vec::Vec<u8>` - The bytes being read. This is the full original list of bytes.

**Methods:**

- `fn new(bytes: Vec<u8>) -> Self` - Create a new [`VecReader`] for `bytes`.

**Trait Implementations:**

- **Reader**
  - `fn read_to_end<'a>(self: &'a  mut Self, buf: &'a  mut Vec<u8>) -> StackFuture<'a, std::io::Result<usize>, STACK_FUTURE_SIZE>`
  - `fn seekable(self: & mut Self) -> Result<& mut dyn SeekableReader, ReaderNotSeekableError>`
- **AsyncRead**
  - `fn poll_read(self: Pin<& mut Self>, _cx: & mut Context, buf: & mut [u8]) -> Poll<futures_io::Result<usize>>`
- **AsyncSeek**
  - `fn poll_seek(self: Pin<& mut Self>, _cx: & mut Context, pos: SeekFrom) -> Poll<std::io::Result<u64>>`



## bevy_asset::io::Writer

*Type Alias*: `dyn AsyncWrite`

A convenience type for an [`AsyncWrite`] object plus the traits it needs to satisfy.



## Module: embedded

Support for embedded assets, which are assets that are included inside the application executable
instead of being deployed alongside it.

See the [`embedded_asset!`] macro for details.

[`embedded_asset!`]: crate::embedded_asset



## Module: file

A backend for [`Asset`] storage in the local filesystem.

It can watch for changed assets and hotload them if the `file_watcher` feature is enabled.

[`Asset`]: crate::Asset



## Module: memory

In-memory [`Asset`] storage backend.

See [`Dir`] for details.

[`Asset`]: crate::Asset



## Module: processor_gated

Tools for waiting for the [`AssetProcessor`] before loading an [`Asset`].

[`AssetProcessor`]: crate::processor::AssetProcessor
[`Asset`]: crate::Asset



