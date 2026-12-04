**async_fs**

# Module: async_fs

## Contents

**Modules**

- [`windows`](#windows) - Windows-specific extensions.

**Structs**

- [`DirBuilder`](#dirbuilder) - A builder for creating directories with configurable options.
- [`DirEntry`](#direntry) - An entry in a directory.
- [`File`](#file) - An open file on the filesystem.
- [`OpenOptions`](#openoptions) - A builder for opening files with configurable options.
- [`ReadDir`](#readdir) - A stream of entries in a directory.

**Functions**

- [`canonicalize`](#canonicalize) - Returns the canonical form of a path.
- [`copy`](#copy) - Copies a file to a new location.
- [`create_dir`](#create_dir) - Creates a new, empty directory at the provided path
- [`create_dir_all`](#create_dir_all) - Recursively create a directory and all of its parent components if they
- [`hard_link`](#hard_link) - Creates a hard link on the filesystem.
- [`metadata`](#metadata) - Reads metadata for a path.
- [`read`](#read) - Reads the entire contents of a file as raw bytes.
- [`read_dir`](#read_dir) - Returns a stream of entries in a directory.
- [`read_link`](#read_link) - Reads a symbolic link and returns the path it points to.
- [`read_to_string`](#read_to_string) - Reads the entire contents of a file as a string.
- [`remove_dir`](#remove_dir) - Removes an empty directory.
- [`remove_dir_all`](#remove_dir_all) - Removes a directory and all of its contents.
- [`remove_file`](#remove_file) - Removes a file.
- [`rename`](#rename) - Renames a file or directory to a new location.
- [`set_permissions`](#set_permissions) - Changes the permissions of a file or directory.
- [`symlink_metadata`](#symlink_metadata) - Reads metadata for a path without following symbolic links.
- [`write`](#write) - Writes a slice of bytes as the new contents of a file.

---

## async_fs::DirBuilder

*Struct*

A builder for creating directories with configurable options.

For Unix-specific options, import the [`DirBuilderExt`][`std::os::unix::fs::DirBuilderExt`]
trait.

**Methods:**

- `fn new() -> DirBuilder` - Creates a blank set of options.
- `fn recursive(self: & mut Self, recursive: bool) -> & mut Self` - Sets the option for recursive mode.
- `fn create<P>(self: &Self, path: P) -> impl Trait` - Creates a directory with the configured options.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## async_fs::DirEntry

*Struct*

An entry in a directory.

A stream of entries in a directory is returned by [`read_dir()`].

For Unix-specific options, import the [`DirEntryExt`][`std::os::unix::fs::DirEntryExt`] trait.

**Tuple Struct**: `()`

**Methods:**

- `fn path(self: &Self) -> PathBuf` - Returns the full path to this entry.
- `fn metadata(self: &Self) -> io::Result<Metadata>` - Reads the metadata for this entry.
- `fn file_type(self: &Self) -> io::Result<FileType>` - Reads the file type for this entry.
- `fn file_name(self: &Self) -> OsString` - Returns the bare name of this entry without the leading path.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## async_fs::File

*Struct*

An open file on the filesystem.

Depending on what options the file was opened with, this type can be used for reading and/or
writing.

Files are automatically closed when they get dropped and any errors detected on closing are
ignored. Use the [`sync_all()`][`File::sync_all()`] method before dropping a file if such
errors need to be handled.

**NOTE:** If writing to a file, make sure to call
[`flush()`][`futures_lite::io::AsyncWriteExt::flush()`], [`sync_data()`][`File::sync_data()`],
or [`sync_all()`][`File::sync_all()`] before dropping the file or else some written data
might get lost!

# Examples

Create a new file and write some bytes to it:

```no_run
use async_fs::File;
use futures_lite::io::AsyncWriteExt;

# futures_lite::future::block_on(async {
let mut file = File::create("a.txt").await?;

file.write_all(b"Hello, world!").await?;
file.flush().await?;
# std::io::Result::Ok(()) });
```

Read the contents of a file into a vector of bytes:

```no_run
use async_fs::File;
use futures_lite::io::AsyncReadExt;

# futures_lite::future::block_on(async {
let mut file = File::open("a.txt").await?;

let mut contents = Vec::new();
file.read_to_end(&mut contents).await?;
# std::io::Result::Ok(()) });
```

**Methods:**

- `fn open<P>(path: P) -> io::Result<File>` - Opens a file in read-only mode.
- `fn create<P>(path: P) -> io::Result<File>` - Opens a file in write-only mode.
- `fn sync_all(self: &Self) -> io::Result<()>` - Synchronizes OS-internal buffered contents and metadata to disk.
- `fn sync_data(self: &Self) -> io::Result<()>` - Synchronizes OS-internal buffered contents to disk.
- `fn set_len(self: &Self, size: u64) -> io::Result<()>` - Truncates or extends the file.
- `fn metadata(self: &Self) -> io::Result<Metadata>` - Reads the file's metadata.
- `fn set_permissions(self: &Self, perm: Permissions) -> io::Result<()>` - Changes the permissions on the file.

**Trait Implementations:**

- **AsHandle**
  - `fn as_handle(self: &Self) -> std::os::windows::io::BorrowedHandle`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **AsyncSeek**
  - `fn poll_seek(self: Pin<& mut Self>, cx: & mut Context, pos: SeekFrom) -> Poll<io::Result<u64>>`
- **From**
  - `fn from(fd: std::os::windows::io::OwnedHandle) -> Self`
- **AsyncWrite**
  - `fn poll_write(self: Pin<& mut Self>, cx: & mut Context, buf: &[u8]) -> Poll<io::Result<usize>>`
  - `fn poll_flush(self: Pin<& mut Self>, cx: & mut Context) -> Poll<io::Result<()>>`
  - `fn poll_close(self: Pin<& mut Self>, cx: & mut Context) -> Poll<io::Result<()>>`
- **AsRawHandle**
  - `fn as_raw_handle(self: &Self) -> std::os::windows::io::RawHandle`
- **AsyncRead**
  - `fn poll_read(self: Pin<& mut Self>, cx: & mut Context, buf: & mut [u8]) -> Poll<io::Result<usize>>`
- **From**
  - `fn from(inner: std::fs::File) -> File`



## async_fs::OpenOptions

*Struct*

A builder for opening files with configurable options.

Files can be opened in [`read`][`OpenOptions::read()`] and/or
[`write`][`OpenOptions::write()`] mode.

The [`append`][`OpenOptions::append()`] option opens files in a special writing mode that
moves the file cursor to the end of file before every write operation.

It is also possible to [`truncate`][`OpenOptions::truncate()`] the file right after opening,
to [`create`][`OpenOptions::create()`] a file if it doesn't exist yet, or to always create a
new file with [`create_new`][`OpenOptions::create_new()`].

# Examples

Open a file for reading:

```no_run
use async_fs::OpenOptions;

# futures_lite::future::block_on(async {
let file = OpenOptions::new()
    .read(true)
    .open("a.txt")
    .await?;
# std::io::Result::Ok(()) });
```

Open a file for both reading and writing, and create it if it doesn't exist yet:

```no_run
use async_fs::OpenOptions;

# futures_lite::future::block_on(async {
let file = OpenOptions::new()
    .read(true)
    .write(true)
    .create(true)
    .open("a.txt")
    .await?;
# std::io::Result::Ok(()) });
```

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> OpenOptions` - Creates a blank set of options.
- `fn read(self: & mut Self, read: bool) -> & mut OpenOptions` - Configures the option for read mode.
- `fn write(self: & mut Self, write: bool) -> & mut OpenOptions` - Configures the option for write mode.
- `fn append(self: & mut Self, append: bool) -> & mut OpenOptions` - Configures the option for append mode.
- `fn truncate(self: & mut Self, truncate: bool) -> & mut OpenOptions` - Configures the option for truncating the previous file.
- `fn create(self: & mut Self, create: bool) -> & mut OpenOptions` - Configures the option for creating a new file if it doesn't exist.
- `fn create_new(self: & mut Self, create_new: bool) -> & mut OpenOptions` - Configures the option for creating a new file or failing if it already exists.
- `fn open<P>(self: &Self, path: P) -> impl Trait` - Opens a file with the configured options.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **OpenOptionsExt**
  - `fn access_mode(self: & mut Self, access: u32) -> & mut Self`
  - `fn share_mode(self: & mut Self, val: u32) -> & mut Self`
  - `fn custom_flags(self: & mut Self, flags: u32) -> & mut Self`
  - `fn attributes(self: & mut Self, val: u32) -> & mut Self`
  - `fn security_qos_flags(self: & mut Self, flags: u32) -> & mut Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## async_fs::ReadDir

*Struct*

A stream of entries in a directory.

This stream is returned by [`read_dir()`] and yields items of type
[`io::Result`]`<`[`DirEntry`]`>`. Each [`DirEntry`] can then retrieve information like entry's
path or metadata.

**Tuple Struct**: `()`

**Trait Implementations:**

- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## async_fs::canonicalize

*Function*

Returns the canonical form of a path.

The returned path is in absolute form with all intermediate components normalized and symbolic
links resolved.

# Errors

An error will be returned in the following situations:

* `path` does not point to an existing file or directory.
* A non-final component in `path` is not a directory.
* Some other I/O error occurred.

# Examples

```no_run
# futures_lite::future::block_on(async {
let path = async_fs::canonicalize(".").await?;
# std::io::Result::Ok(()) });
```

```rust
fn canonicalize<P>(path: P) -> io::Result<std::path::PathBuf>
```



## async_fs::copy

*Function*

Copies a file to a new location.

On success, the total number of bytes copied is returned and equals the length of the `dst`
file after this operation.

The old contents of `dst` will be overwritten. If `src` and `dst` both point to the same
file, then the file will likely get truncated as a result of this operation.

If you're working with open [`File`]s and want to copy contents through those types, use
[`futures_lite::io::copy()`] instead.

# Errors

An error will be returned in the following situations:

* `src` does not point to an existing file.
* The current process lacks permissions to read `src` or write `dst`.
* Some other I/O error occurred.

# Examples

```no_run
# futures_lite::future::block_on(async {
let num_bytes = async_fs::copy("a.txt", "b.txt").await?;
# std::io::Result::Ok(()) });
```

```rust
fn copy<P, Q>(src: P, dst: Q) -> io::Result<u64>
```



## async_fs::create_dir

*Function*

Creates a new, empty directory at the provided path

# Platform-specific behavior

This function currently corresponds to the `mkdir` function on Unix
and the `CreateDirectory` function on Windows.
Note that, this [may change in the future][changes].

[changes]: io#platform-specific-behavior

**NOTE**: If a parent of the given path doesn't exist, this function will
return an error. To create a directory and all its missing parents at the
same time, use the [`create_dir_all`] function.

# Errors

This function will return an error in the following situations, but is not
limited to just these cases:

* User lacks permissions to create directory at `path`.
* A parent of the given path doesn't exist. (To create a directory and all
  its missing parents at the same time, use the [`create_dir_all`]
  function.)
* `path` already exists.

# Examples

```no_run
use std::fs;

fn main() -> std::io::Result<()> {
    fs::create_dir("/some/dir")?;
    Ok(())
}
```

```rust
fn create_dir<P>(path: P) -> io::Result<()>
```



## async_fs::create_dir_all

*Function*

Recursively create a directory and all of its parent components if they
are missing.

# Platform-specific behavior

This function currently corresponds to the `mkdir` function on Unix
and the `CreateDirectory` function on Windows.
Note that, this [may change in the future][changes].

[changes]: io#platform-specific-behavior

# Errors

This function will return an error in the following situations, but is not
limited to just these cases:

* If any directory in the path specified by `path`
  does not already exist and it could not be created otherwise. The specific
  error conditions for when a directory is being created (after it is
  determined to not exist) are outlined by [`fs::create_dir`].

Notable exception is made for situations where any of the directories
specified in the `path` could not be created as it was being created concurrently.
Such cases are considered to be successful. That is, calling `create_dir_all`
concurrently from multiple threads or processes is guaranteed not to fail
due to a race condition with itself.

[`fs::create_dir`]: create_dir

# Examples

```no_run
use std::fs;

fn main() -> std::io::Result<()> {
    fs::create_dir_all("/some/dir")?;
    Ok(())
}
```

```rust
fn create_dir_all<P>(path: P) -> io::Result<()>
```



## async_fs::hard_link

*Function*

Creates a hard link on the filesystem.

The `dst` path will be a link pointing to the `src` path. Note that operating systems often
require these two paths to be located on the same filesystem.

# Errors

An error will be returned in the following situations:

* `src` does not point to an existing file.
* Some other I/O error occurred.

# Examples

```no_run
# futures_lite::future::block_on(async {
async_fs::hard_link("a.txt", "b.txt").await?;
# std::io::Result::Ok(()) });
```

```rust
fn hard_link<P, Q>(src: P, dst: Q) -> io::Result<()>
```



## async_fs::metadata

*Function*

Reads metadata for a path.

This function will traverse symbolic links to read metadata for the target file or directory.
If you want to read metadata without following symbolic links, use [`symlink_metadata()`]
instead.

# Errors

An error will be returned in the following situations:

* `path` does not point to an existing file or directory.
* The current process lacks permissions to read metadata for the path.
* Some other I/O error occurred.

# Examples

```no_run
# futures_lite::future::block_on(async {
let perm = async_fs::metadata("a.txt").await?.permissions();
# std::io::Result::Ok(()) });
```

```rust
fn metadata<P>(path: P) -> io::Result<Metadata>
```



## async_fs::read

*Function*

Reads the entire contents of a file as raw bytes.

This is a convenience function for reading entire files. It pre-allocates a buffer based on the
file size when available, so it is typically faster than manually opening a file and reading
from it.

If you want to read the contents as a string, use [`read_to_string()`] instead.

# Errors

An error will be returned in the following situations:

* `path` does not point to an existing file.
* The current process lacks permissions to read the file.
* Some other I/O error occurred.

# Examples

```no_run
# futures_lite::future::block_on(async {
let contents = async_fs::read("a.txt").await?;
# std::io::Result::Ok(()) });
```

```rust
fn read<P>(path: P) -> io::Result<Vec<u8>>
```



## async_fs::read_dir

*Function*

Returns a stream of entries in a directory.

The stream yields items of type [`io::Result`]`<`[`DirEntry`]`>`. Note that I/O errors can
occur while reading from the stream.

# Errors

An error will be returned in the following situations:

* `path` does not point to an existing directory.
* The current process lacks permissions to read the contents of the directory.
* Some other I/O error occurred.

# Examples

```no_run
# futures_lite::future::block_on(async {
use futures_lite::stream::StreamExt;

let mut entries = async_fs::read_dir(".").await?;

while let Some(entry) = entries.try_next().await? {
    println!("{}", entry.file_name().to_string_lossy());
}
# std::io::Result::Ok(()) });
```

```rust
fn read_dir<P>(path: P) -> io::Result<ReadDir>
```



## async_fs::read_link

*Function*

Reads a symbolic link and returns the path it points to.

# Errors

An error will be returned in the following situations:

* `path` does not point to an existing link.
* Some other I/O error occurred.

# Examples

```no_run
# futures_lite::future::block_on(async {
let path = async_fs::read_link("a.txt").await?;
# std::io::Result::Ok(()) });
```

```rust
fn read_link<P>(path: P) -> io::Result<std::path::PathBuf>
```



## async_fs::read_to_string

*Function*

Reads the entire contents of a file as a string.

This is a convenience function for reading entire files. It pre-allocates a string based on the
file size when available, so it is typically faster than manually opening a file and reading
from it.

If you want to read the contents as raw bytes, use [`read()`] instead.

# Errors

An error will be returned in the following situations:

* `path` does not point to an existing file.
* The current process lacks permissions to read the file.
* The contents of the file cannot be read as a UTF-8 string.
* Some other I/O error occurred.

# Examples

```no_run
# futures_lite::future::block_on(async {
let contents = async_fs::read_to_string("a.txt").await?;
# std::io::Result::Ok(()) });
```

```rust
fn read_to_string<P>(path: P) -> io::Result<String>
```



## async_fs::remove_dir

*Function*

Removes an empty directory.

Note that this function can only delete an empty directory. If you want to delete a directory
and all of its contents, use [`remove_dir_all()`] instead.

# Errors

An error will be returned in the following situations:

* `path` is not an existing and empty directory.
* The current process lacks permissions to remove the directory.
* Some other I/O error occurred.

# Examples

```no_run
# futures_lite::future::block_on(async {
async_fs::remove_dir("./some/directory").await?;
# std::io::Result::Ok(()) });
```

```rust
fn remove_dir<P>(path: P) -> io::Result<()>
```



## async_fs::remove_dir_all

*Function*

Removes a directory and all of its contents.

# Errors

An error will be returned in the following situations:

* `path` is not an existing directory.
* The current process lacks permissions to remove the directory.
* Some other I/O error occurred.

# Examples

```no_run
# futures_lite::future::block_on(async {
async_fs::remove_dir_all("./some/directory").await?;
# std::io::Result::Ok(()) });
```

```rust
fn remove_dir_all<P>(path: P) -> io::Result<()>
```



## async_fs::remove_file

*Function*

Removes a file.

# Errors

An error will be returned in the following situations:

* `path` does not point to an existing file.
* The current process lacks permissions to remove the file.
* Some other I/O error occurred.

# Examples

```no_run
# futures_lite::future::block_on(async {
async_fs::remove_file("a.txt").await?;
# std::io::Result::Ok(()) });
```

```rust
fn remove_file<P>(path: P) -> io::Result<()>
```



## async_fs::rename

*Function*

Renames a file or directory to a new location.

If a file or directory already exists at the target location, it will be overwritten by this
operation.

# Errors

An error will be returned in the following situations:

* `src` does not point to an existing file or directory.
* `src` and `dst` are on different filesystems.
* The current process lacks permissions to do the rename operation.
* Some other I/O error occurred.

# Examples

```no_run
# futures_lite::future::block_on(async {
async_fs::rename("a.txt", "b.txt").await?;
# std::io::Result::Ok(()) });
```

```rust
fn rename<P, Q>(src: P, dst: Q) -> io::Result<()>
```



## async_fs::set_permissions

*Function*

Changes the permissions of a file or directory.

# Errors

An error will be returned in the following situations:

* `path` does not point to an existing file or directory.
* The current process lacks permissions to change attributes on the file or directory.
* Some other I/O error occurred.

# Examples

```no_run
# futures_lite::future::block_on(async {
let mut perm = async_fs::metadata("a.txt").await?.permissions();
perm.set_readonly(true);
async_fs::set_permissions("a.txt", perm).await?;
# std::io::Result::Ok(()) });
```

```rust
fn set_permissions<P>(path: P, perm: Permissions) -> io::Result<()>
```



## async_fs::symlink_metadata

*Function*

Reads metadata for a path without following symbolic links.

If you want to follow symbolic links before reading metadata of the target file or directory,
use [`metadata()`] instead.

# Errors

An error will be returned in the following situations:

* `path` does not point to an existing file or directory.
* The current process lacks permissions to read metadata for the path.
* Some other I/O error occurred.

# Examples

```no_run
# futures_lite::future::block_on(async {
let perm = async_fs::symlink_metadata("a.txt").await?.permissions();
# std::io::Result::Ok(()) });
```

```rust
fn symlink_metadata<P>(path: P) -> io::Result<Metadata>
```



## Module: windows

Windows-specific extensions.



## async_fs::write

*Function*

Writes a slice of bytes as the new contents of a file.

This function will create a file if it does not exist, and will entirely replace its contents
if it does.

# Errors

An error will be returned in the following situations:

* The file's parent directory does not exist.
* The current process lacks permissions to write to the file.
* Some other I/O error occurred.

# Examples

```no_run
# futures_lite::future::block_on(async {
async_fs::write("a.txt", b"Hello world!").await?;
# std::io::Result::Ok(()) });
```

```rust
fn write<P, C>(path: P, contents: C) -> io::Result<()>
```



