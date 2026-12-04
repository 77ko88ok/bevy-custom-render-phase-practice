**async_fs > OpenOptions**

# Module: OpenOptions

## Contents

**Functions**

- [`append`](#append) - Configures the option for append mode.
- [`create`](#create) - Configures the option for creating a new file if it doesn't exist.
- [`create_new`](#create_new) - Configures the option for creating a new file or failing if it already exists.
- [`open`](#open) - Opens a file with the configured options.
- [`read`](#read) - Configures the option for read mode.
- [`truncate`](#truncate) - Configures the option for truncating the previous file.
- [`write`](#write) - Configures the option for write mode.

---

## async_fs::OpenOptions::append

*Function*

Configures the option for append mode.

When set to `true`, this option means the file will be writable after opening and the file
cursor will be moved to the end of file before every write operation.

# Examples

```no_run
use async_fs::OpenOptions;

# futures_lite::future::block_on(async {
let file = OpenOptions::new()
    .append(true)
    .open("a.txt")
    .await?;
# std::io::Result::Ok(()) });
```

```rust
fn append(self: & mut Self, append: bool) -> & mut OpenOptions
```



## async_fs::OpenOptions::create

*Function*

Configures the option for creating a new file if it doesn't exist.

When set to `true`, this option means a new file will be created if it doesn't exist.

The file must be opened in [`write`][`OpenOptions::write()`] or
[`append`][`OpenOptions::append()`] mode for file creation to work.

# Examples

```no_run
use async_fs::OpenOptions;

# futures_lite::future::block_on(async {
let file = OpenOptions::new()
    .write(true)
    .create(true)
    .open("a.txt")
    .await?;
# std::io::Result::Ok(()) });
```

```rust
fn create(self: & mut Self, create: bool) -> & mut OpenOptions
```



## async_fs::OpenOptions::create_new

*Function*

Configures the option for creating a new file or failing if it already exists.

When set to `true`, this option means a new file will be created, or the open operation
will fail if the file already exists.

The file must be opened in [`write`][`OpenOptions::write()`] or
[`append`][`OpenOptions::append()`] mode for file creation to work.

# Examples

```no_run
use async_fs::OpenOptions;

# futures_lite::future::block_on(async {
let file = OpenOptions::new()
    .write(true)
    .create_new(true)
    .open("a.txt")
    .await?;
# std::io::Result::Ok(()) });
```

```rust
fn create_new(self: & mut Self, create_new: bool) -> & mut OpenOptions
```



## async_fs::OpenOptions::open

*Function*

Opens a file with the configured options.

# Errors

An error will be returned in the following situations:

* The file does not exist and neither [`create`] nor [`create_new`] were set.
* The file's parent directory does not exist.
* The current process lacks permissions to open the file in the configured mode.
* The file already exists and [`create_new`] was set.
* Invalid combination of options was used, like [`truncate`] was set but [`write`] wasn't,
  or none of [`read`], [`write`], and [`append`] modes was set.
* An OS-level occurred, like too many files are open or the file name is too long.
* Some other I/O error occurred.

[`read`]: `OpenOptions::read()`
[`write`]: `OpenOptions::write()`
[`append`]: `OpenOptions::append()`
[`truncate`]: `OpenOptions::truncate()`
[`create`]: `OpenOptions::create()`
[`create_new`]: `OpenOptions::create_new()`

# Examples

```no_run
use async_fs::OpenOptions;

# futures_lite::future::block_on(async {
let file = OpenOptions::new()
    .read(true)
    .open("a.txt")
    .await?;
# std::io::Result::Ok(()) });
```

```rust
fn open<P>(self: &Self, path: P) -> impl Trait
```



## async_fs::OpenOptions::read

*Function*

Configures the option for read mode.

When set to `true`, this option means the file will be readable after opening.

# Examples

```no_run
use async_fs::OpenOptions;

# futures_lite::future::block_on(async {
let file = OpenOptions::new()
    .read(true)
    .open("a.txt")
    .await?;
# std::io::Result::Ok(()) });
```

```rust
fn read(self: & mut Self, read: bool) -> & mut OpenOptions
```



## async_fs::OpenOptions::truncate

*Function*

Configures the option for truncating the previous file.

When set to `true`, the file will be truncated to the length of 0 bytes.

The file must be opened in [`write`][`OpenOptions::write()`] or
[`append`][`OpenOptions::append()`] mode for truncation to work.

# Examples

```no_run
use async_fs::OpenOptions;

# futures_lite::future::block_on(async {
let file = OpenOptions::new()
    .write(true)
    .truncate(true)
    .open("a.txt")
    .await?;
# std::io::Result::Ok(()) });
```

```rust
fn truncate(self: & mut Self, truncate: bool) -> & mut OpenOptions
```



## async_fs::OpenOptions::write

*Function*

Configures the option for write mode.

When set to `true`, this option means the file will be writable after opening.

If the file already exists, write calls on it will overwrite the previous contents without
truncating it.

# Examples

```no_run
use async_fs::OpenOptions;

# futures_lite::future::block_on(async {
let file = OpenOptions::new()
    .write(true)
    .open("a.txt")
    .await?;
# std::io::Result::Ok(()) });
```

```rust
fn write(self: & mut Self, write: bool) -> & mut OpenOptions
```



