**async_fs > windows**

# Module: windows

## Contents

**Functions**

- [`symlink_dir`](#symlink_dir) - Creates a new directory symbolic link on the filesystem.
- [`symlink_file`](#symlink_file) - Creates a new file symbolic link on the filesystem.

**Traits**

- [`OpenOptionsExt`](#openoptionsext) - Windows-specific extensions to [`OpenOptions`].

---

## async_fs::windows::OpenOptionsExt

*Trait*

Windows-specific extensions to [`OpenOptions`].

**Methods:**

- `access_mode`: Overrides the `dwDesiredAccess` argument to the call to [`CreateFile`]
- `share_mode`: Overrides the `dwShareMode` argument to the call to [`CreateFile`] with
- `custom_flags`: Sets extra flags for the `dwFileFlags` argument to the call to
- `attributes`: Sets the `dwFileAttributes` argument to the call to [`CreateFile2`] to
- `security_qos_flags`: Sets the `dwSecurityQosFlags` argument to the call to [`CreateFile2`] to



## async_fs::windows::symlink_dir

*Function*

Creates a new directory symbolic link on the filesystem.

The `dst` path will be a directory symbolic link pointing to the `src` path.

# Examples

```no_run
# futures_lite::future::block_on(async {
async_fs::windows::symlink_dir("a", "b").await?;
# std::io::Result::Ok(()) });
```

```rust
fn symlink_dir<P, Q>(src: P, dst: Q) -> io::Result<()>
```



## async_fs::windows::symlink_file

*Function*

Creates a new file symbolic link on the filesystem.

The `dst` path will be a file symbolic link pointing to the `src` path.

# Examples

```no_run
# futures_lite::future::block_on(async {
async_fs::windows::symlink_file("a.txt", "b.txt").await?;
# std::io::Result::Ok(()) });
```

```rust
fn symlink_file<P, Q>(src: P, dst: Q) -> io::Result<()>
```



