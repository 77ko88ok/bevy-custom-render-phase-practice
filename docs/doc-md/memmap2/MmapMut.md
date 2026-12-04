**memmap2 > MmapMut**

# Module: MmapMut

## Contents

**Functions**

- [`make_read_only`](#make_read_only) - Returns an immutable version of this memory mapped buffer.
- [`map_anon`](#map_anon) - Creates an anonymous memory map.
- [`map_mut`](#map_mut) - Creates a writeable memory map backed by a file.

---

## memmap2::MmapMut::make_read_only

*Function*

Returns an immutable version of this memory mapped buffer.

If the memory map is file-backed, the file must have been opened with read permissions.

# Errors

This method returns an error when the underlying system call fails, which can happen for a
variety of reasons, such as when the file has not been opened with read permissions.

# Example

```
use std::io::Write;
use std::path::PathBuf;

use memmap2::{Mmap, MmapMut};

# fn main() -> std::io::Result<()> {
let mut mmap = MmapMut::map_anon(128)?;

(&mut mmap[..]).write(b"Hello, world!")?;

let mmap: Mmap = mmap.make_read_only()?;
# Ok(())
# }
```

```rust
fn make_read_only(self: Self) -> std::io::Result<Mmap>
```



## memmap2::MmapMut::map_anon

*Function*

Creates an anonymous memory map.

This is equivalent to calling `MmapOptions::new().len(length).map_anon()`.

# Errors

This method returns an error when the underlying system call fails or
when `len > isize::MAX`.

Returns [`ErrorKind::Unsupported`] on unsupported platforms.

```rust
fn map_anon(length: usize) -> std::io::Result<MmapMut>
```



## memmap2::MmapMut::map_mut

*Function*

Creates a writeable memory map backed by a file.

This is equivalent to calling `MmapOptions::new().map_mut(file)`.

# Safety

See the [type-level][MmapMut] docs for why this function is unsafe.

# Errors

This method returns an error when the underlying system call fails, which can happen for a
variety of reasons, such as when the file is not open with read and write permissions.

Returns [`ErrorKind::Unsupported`] on unsupported platforms.

# Example

```
use std::fs::OpenOptions;
use std::path::PathBuf;

use memmap2::MmapMut;
#
# fn main() -> std::io::Result<()> {
# let tempdir = tempfile::tempdir()?;
let path: PathBuf = /* path to file */
#   tempdir.path().join("map_mut");
let file = OpenOptions::new()
                       .read(true)
                       .write(true)
                       .create(true)
                       .truncate(true)
                       .open(&path)?;
file.set_len(13)?;

let mut mmap = unsafe { MmapMut::map_mut(&file)? };

mmap.copy_from_slice(b"Hello, world!");
# Ok(())
# }
```

```rust
fn map_mut<T>(file: T) -> std::io::Result<MmapMut>
```



