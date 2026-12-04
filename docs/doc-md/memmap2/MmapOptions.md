**memmap2 > MmapOptions**

# Module: MmapOptions

## Contents

**Functions**

- [`len`](#len) - Configures the created memory mapped buffer to be `len` bytes long.
- [`map`](#map) - Creates a read-only memory map backed by a file.
- [`map_anon`](#map_anon) - Creates an anonymous memory map.
- [`map_copy`](#map_copy) - Creates a copy-on-write memory map backed by a file.
- [`map_copy_read_only`](#map_copy_read_only) - Creates a copy-on-write read-only memory map backed by a file.
- [`map_exec`](#map_exec) - Creates a readable and executable memory map backed by a file.
- [`map_if_safe`](#map_if_safe) - Creates a read-only memory map backed by a file, after
- [`map_mut`](#map_mut) - Creates a writeable memory map backed by a file.

---

## memmap2::MmapOptions::len

*Function*

Configures the created memory mapped buffer to be `len` bytes long.

This option is mandatory for anonymous memory maps.

For file-backed memory maps, the length will default to the file length.

# Example

```
use memmap2::MmapOptions;
use std::fs::File;

# fn main() -> std::io::Result<()> {
let mmap = unsafe {
    MmapOptions::new()
                .len(9)
                .map(&File::open("README.md")?)?
};
assert_eq!(&b"# memmap2"[..], &mmap[..]);
# Ok(())
# }
```

```rust
fn len(self: & mut Self, len: usize) -> & mut Self
```



## memmap2::MmapOptions::map

*Function*

Creates a read-only memory map backed by a file.

# Safety

See the [type-level][MmapOptions] docs for why this function is unsafe.

# Errors

This method returns an error when the underlying system call fails, which can happen for a
variety of reasons, such as when the file is not open with read permissions.

Returns [`ErrorKind::Unsupported`] on unsupported platforms.

# Example

```
use memmap2::MmapOptions;
use std::fs::File;
use std::io::Read;

# fn main() -> std::io::Result<()> {
let mut file = File::open("LICENSE-APACHE")?;

let mut contents = Vec::new();
file.read_to_end(&mut contents)?;

let mmap = unsafe {
    MmapOptions::new().map(&file)?
};

assert_eq!(&contents[..], &mmap[..]);
# Ok(())
# }
```

```rust
fn map<T>(self: &Self, file: T) -> std::io::Result<Mmap>
```



## memmap2::MmapOptions::map_anon

*Function*

Creates an anonymous memory map.

The memory map length should be configured using [`MmapOptions::len()`]
before creating an anonymous memory map, otherwise a zero-length mapping
will be created.

# Errors

This method returns an error when the underlying system call fails or
when `len > isize::MAX`.

Returns [`ErrorKind::Unsupported`] on unsupported platforms.

```rust
fn map_anon(self: &Self) -> std::io::Result<MmapMut>
```



## memmap2::MmapOptions::map_copy

*Function*

Creates a copy-on-write memory map backed by a file.

Data written to the memory map will not be visible by other processes,
and will not be carried through to the underlying file.

# Safety

See the [type-level][MmapOptions] docs for why this function is unsafe.

# Errors

This method returns an error when the underlying system call fails, which can happen for a
variety of reasons, such as when the file is not open with writable permissions.

Returns [`ErrorKind::Unsupported`] on unsupported platforms.

# Example

```
use memmap2::MmapOptions;
use std::fs::File;
use std::io::Write;

# fn main() -> std::io::Result<()> {
let file = File::open("LICENSE-APACHE")?;
let mut mmap = unsafe { MmapOptions::new().map_copy(&file)? };
(&mut mmap[..]).write_all(b"Hello, world!")?;
# Ok(())
# }
```

```rust
fn map_copy<T>(self: &Self, file: T) -> std::io::Result<MmapMut>
```



## memmap2::MmapOptions::map_copy_read_only

*Function*

Creates a copy-on-write read-only memory map backed by a file.

# Safety

See the [type-level][MmapOptions] docs for why this function is unsafe.

# Errors

This method returns an error when the underlying system call fails, which can happen for a
variety of reasons, such as when the file is not open with read permissions.

Returns [`ErrorKind::Unsupported`] on unsupported platforms.

# Example

```
use memmap2::MmapOptions;
use std::fs::File;
use std::io::Read;

# fn main() -> std::io::Result<()> {
let mut file = File::open("README.md")?;

let mut contents = Vec::new();
file.read_to_end(&mut contents)?;

let mmap = unsafe {
    MmapOptions::new().map_copy_read_only(&file)?
};

assert_eq!(&contents[..], &mmap[..]);
# Ok(())
# }
```

```rust
fn map_copy_read_only<T>(self: &Self, file: T) -> std::io::Result<Mmap>
```



## memmap2::MmapOptions::map_exec

*Function*

Creates a readable and executable memory map backed by a file.

# Safety

See the [type-level][MmapOptions] docs for why this function is unsafe.

# Errors

This method returns an error when the underlying system call fails, which can happen for a
variety of reasons, such as when the file is not open with read permissions.

Returns [`ErrorKind::Unsupported`] on unsupported platforms.

```rust
fn map_exec<T>(self: &Self, file: T) -> std::io::Result<Mmap>
```



## memmap2::MmapOptions::map_if_safe

*Function*

Creates a read-only memory map backed by a file, after
verifying that the backing file is immutable.

Unlike [`map()`], this method is not `unsafe` because it verifies that
the underlying file cannot be modified or truncated. The mapped region
must fit within the current file size.

Returns `Ok(None)` if the file cannot be proven immutable (including
on platforms where this check is not supported). Returns `Err` only
for unexpected I/O errors.

Currently, immutability is recognized on Linux, Android, and FreeBSD
via:

- A memfd sealed with at least `F_SEAL_SHRINK` and `F_SEAL_WRITE`, or
- A file with fs-verity enabled (Linux and Android only).

[`map()`]: MmapOptions::map()

```rust
fn map_if_safe<T>(self: &Self, file: T) -> Result<Mmap, MapIfSafeError>
```



## memmap2::MmapOptions::map_mut

*Function*

Creates a writeable memory map backed by a file.

# Safety

See the [type-level][MmapOptions] docs for why this function is unsafe.

# Errors

This method returns an error when the underlying system call fails, which can happen for a
variety of reasons, such as when the file is not open with read and write permissions.

Returns [`ErrorKind::Unsupported`] on unsupported platforms.

# Example

```
use std::fs::OpenOptions;
use std::path::PathBuf;

use memmap2::MmapOptions;
#
# fn main() -> std::io::Result<()> {
# let tempdir = tempfile::tempdir()?;
let path: PathBuf = /* path to file */
#   tempdir.path().join("map_mut");
let file = OpenOptions::new().read(true).write(true).create(true).truncate(true).open(&path)?;
file.set_len(13)?;

let mut mmap = unsafe {
    MmapOptions::new().map_mut(&file)?
};

mmap.copy_from_slice(b"Hello, world!");
# Ok(())
# }
```

```rust
fn map_mut<T>(self: &Self, file: T) -> std::io::Result<MmapMut>
```



