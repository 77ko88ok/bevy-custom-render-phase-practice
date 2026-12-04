**async_fs > File**

# Module: File

## Contents

**Functions**

- [`sync_all`](#sync_all) - Synchronizes OS-internal buffered contents and metadata to disk.
- [`sync_data`](#sync_data) - Synchronizes OS-internal buffered contents to disk.

---

## async_fs::File::sync_all

*Function*

Synchronizes OS-internal buffered contents and metadata to disk.

This function will ensure that all in-memory data reaches the filesystem.

This can be used to handle errors that would otherwise only be caught by closing the file.
When a file is dropped, errors in synchronizing this in-memory data are ignored.

# Examples

```no_run
use async_fs::File;
use futures_lite::io::AsyncWriteExt;

# futures_lite::future::block_on(async {
let mut file = File::create("a.txt").await?;

file.write_all(b"Hello, world!").await?;
file.sync_all().await?;
# std::io::Result::Ok(()) });
```

```rust
fn sync_all(self: &Self) -> io::Result<()>
```



## async_fs::File::sync_data

*Function*

Synchronizes OS-internal buffered contents to disk.

This is similar to [`sync_all()`][`File::sync_data()`], except that file metadata may not
be synchronized.

This is intended for use cases that must synchronize the contents of the file, but don't
need the file metadata synchronized to disk.

Note that some platforms may simply implement this in terms of
[`sync_all()`][`File::sync_data()`].

# Examples

```no_run
use async_fs::File;
use futures_lite::io::AsyncWriteExt;

# futures_lite::future::block_on(async {
let mut file = File::create("a.txt").await?;

file.write_all(b"Hello, world!").await?;
file.sync_data().await?;
# std::io::Result::Ok(()) });
```

```rust
fn sync_data(self: &Self) -> io::Result<()>
```



