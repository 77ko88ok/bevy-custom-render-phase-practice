**memmap2 > Mmap**

# Module: Mmap

## Contents

**Functions**

- [`make_mut`](#make_mut) - Transition the memory map to be writable.
- [`map`](#map) - Creates a read-only memory map backed by a file.

---

## memmap2::Mmap::make_mut

*Function*

Transition the memory map to be writable.

If the memory map is file-backed, the file must have been opened with write permissions.

# Errors

This method returns an error when the underlying system call fails, which can happen for a
variety of reasons, such as when the file is not open with writable permissions.

# Example

```
use memmap2::Mmap;
use std::ops::DerefMut;
use std::io::Write;
# use std::fs::OpenOptions;

# fn main() -> std::io::Result<()> {
# let tempdir = tempfile::tempdir()?;
let file = /* file opened with write permissions */
#          OpenOptions::new()
#                      .read(true)
#                      .write(true)
#                      .create(true)
#                      .truncate(true)
#                      .open(tempdir.path()
#                      .join("make_mut"))?;
# file.set_len(128)?;
let mmap = unsafe { Mmap::map(&file)? };
// ... use the read-only memory map ...
let mut mut_mmap = mmap.make_mut()?;
mut_mmap.deref_mut().write_all(b"hello, world!")?;
# Ok(())
# }
```

```rust
fn make_mut(self: Self) -> std::io::Result<MmapMut>
```



## memmap2::Mmap::map

*Function*

Creates a read-only memory map backed by a file.

This is equivalent to calling `MmapOptions::new().map(file)`.

# Safety

See the [type-level][Mmap] docs for why this function is unsafe.

# Errors

This method returns an error when the underlying system call fails, which can happen for a
variety of reasons, such as when the file is not open with read permissions.

Returns [`ErrorKind::Unsupported`] on unsupported platforms.

# Example

```
use std::fs::File;
use std::io::Read;

use memmap2::Mmap;

# fn main() -> std::io::Result<()> {
let mut file = File::open("LICENSE-APACHE")?;

let mut contents = Vec::new();
file.read_to_end(&mut contents)?;

let mmap = unsafe { Mmap::map(&file)?  };

assert_eq!(&contents[..], &mmap[..]);
# Ok(())
# }
```

```rust
fn map<T>(file: T) -> std::io::Result<Mmap>
```



