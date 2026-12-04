**memmap2**

# Module: memmap2

## Contents

**Structs**

- [`MapIfSafeError`](#mapifsafeerror) - Error returned by [`MmapOptions::map_if_safe()`].
- [`Mmap`](#mmap) - A handle to an immutable memory mapped buffer.
- [`MmapMut`](#mmapmut) - A handle to a mutable memory mapped buffer.
- [`MmapOptions`](#mmapoptions) - A memory map builder, providing advanced options and flags for specifying memory map behavior.
- [`MmapRaw`](#mmapraw) - A handle to a raw memory mapped buffer.
- [`MmapRawDescriptor`](#mmaprawdescriptor)

**Traits**

- [`MmapAsRawDesc`](#mmapasrawdesc)

---

## memmap2::MapIfSafeError

*Struct*

Error returned by [`MmapOptions::map_if_safe()`].

Allows you to distinguish between three failure modes:

* Safe mapping is not supported on this platform.
* Trying to map an unsafe file descriptor.
* The map attempt itself failed.

The error is convertible to [`std::io::Error`].

**Methods:**

- `fn not_supported(self: &Self) -> bool` - Indicates that safe mapping is not supported at all on this platform.
- `fn not_safe(self: &Self) -> bool` - Indicates if the map was refused because mapping the file descriptor is not safe.
- `fn map_failed(self: &Self) -> bool` - Indicates if the file descriptor to be mapped was considered safe, but the mapping itself failed.

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## memmap2::Mmap

*Struct*

A handle to an immutable memory mapped buffer.

A `Mmap` may be backed by a file, or it can be anonymous map, backed by volatile memory. Use
[`MmapOptions`] or [`map()`] to create a file-backed memory map. To create an immutable
anonymous memory map, first create a mutable anonymous memory map, and then make it immutable
with [`MmapMut::make_read_only()`].

A file backed `Mmap` is created by `&File` reference, and will remain valid even after the
`File` is dropped. In other words, the `Mmap` handle is completely independent of the `File`
used to create it. For consistency, on some platforms this is achieved by duplicating the
underlying file handle. The memory will be unmapped when the `Mmap` handle is dropped.

Dereferencing and accessing the bytes of the buffer may result in page faults (e.g. swapping
the mapped pages into physical memory) though the details of this are platform specific.

`Mmap` is [`Sync`] and [`Send`].

See [`MmapMut`] for the mutable version.

## Safety

All file-backed memory map constructors are marked `unsafe` because of the potential for
*Undefined Behavior* (UB) using the map if the underlying file is subsequently modified, in or
out of process. Applications must consider the risk and take appropriate precautions when using
file-backed maps. Solutions such as file permissions, locks or process-private (e.g. unlinked)
files exist but are platform specific and limited.

## Example

```
use memmap2::MmapOptions;
use std::io::Write;
use std::fs::File;

# fn main() -> std::io::Result<()> {
let file = File::open("README.md")?;
let mmap = unsafe { MmapOptions::new().map(&file)? };
assert_eq!(b"# memmap2", &mmap[0..9]);
# Ok(())
# }
```

[`map()`]: Mmap::map()

**Methods:**

- `fn map<T>(file: T) -> std::io::Result<Mmap>` - Creates a read-only memory map backed by a file.
- `fn map_if_safe<T>(file: T) -> Result<Mmap, MapIfSafeError>` - Creates a read-only memory map backed by a file, verifying that the
- `fn make_mut(self: Self) -> std::io::Result<MmapMut>` - Transition the memory map to be writable.

**Trait Implementations:**

- **AsRef**
  - `fn as_ref(self: &Self) -> &[u8]`
- **Deref**
  - `fn deref(self: &Self) -> &[u8]`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut fmt::Formatter) -> fmt::Result`



## memmap2::MmapAsRawDesc

*Trait*

**Methods:**

- `as_raw_desc`



## memmap2::MmapMut

*Struct*

A handle to a mutable memory mapped buffer.

A file-backed `MmapMut` buffer may be used to read from or write to a file. An anonymous
`MmapMut` buffer may be used any place that an in-memory byte buffer is needed. Use
[`MmapMut::map_mut()`] and [`MmapMut::map_anon()`] to create a mutable memory map of the
respective types, or [`MmapOptions::map_mut()`] and [`MmapOptions::map_anon()`] if non-default
options are required.

A file backed `MmapMut` is created by `&File` reference, and will remain valid even after the
`File` is dropped. In other words, the `MmapMut` handle is completely independent of the `File`
used to create it. For consistency, on some platforms this is achieved by duplicating the
underlying file handle. The memory will be unmapped when the `MmapMut` handle is dropped.

Dereferencing and accessing the bytes of the buffer may result in page faults (e.g. swapping
the mapped pages into physical memory) though the details of this are platform specific.

`MmapMut` is [`Sync`] and [`Send`].

See [`Mmap`] for the immutable version.

## Safety

All file-backed memory map constructors are marked `unsafe` because of the potential for
*Undefined Behavior* (UB) using the map if the underlying file is subsequently modified, in or
out of process. Applications must consider the risk and take appropriate precautions when using
file-backed maps. Solutions such as file permissions, locks or process-private (e.g. unlinked)
files exist but are platform specific and limited.

**Methods:**

- `fn map_mut<T>(file: T) -> std::io::Result<MmapMut>` - Creates a writeable memory map backed by a file.
- `fn map_anon(length: usize) -> std::io::Result<MmapMut>` - Creates an anonymous memory map.
- `fn flush(self: &Self) -> std::io::Result<()>` - Flushes outstanding memory map modifications to disk.
- `fn flush_async(self: &Self) -> std::io::Result<()>` - Asynchronously flushes outstanding memory map modifications to disk.
- `fn flush_range(self: &Self, offset: usize, len: usize) -> std::io::Result<()>` - Flushes outstanding memory map modifications in the range to disk.
- `fn flush_async_range(self: &Self, offset: usize, len: usize) -> std::io::Result<()>` - Asynchronously flushes outstanding memory map modifications in the range to disk.
- `fn make_read_only(self: Self) -> std::io::Result<Mmap>` - Returns an immutable version of this memory mapped buffer.
- `fn make_exec(self: Self) -> std::io::Result<Mmap>` - Transition the memory map to be readable and executable.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, fmt: & mut fmt::Formatter) -> fmt::Result`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut [u8]`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[u8]`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut [u8]`
- **Deref**
  - `fn deref(self: &Self) -> &[u8]`



## memmap2::MmapOptions

*Struct*

A memory map builder, providing advanced options and flags for specifying memory map behavior.

`MmapOptions` can be used to create an anonymous memory map using [`map_anon()`], or a
file-backed memory map using one of [`map()`], [`map_mut()`], [`map_exec()`],
[`map_copy()`], or [`map_copy_read_only()`].

## Safety

All file-backed memory map constructors are marked `unsafe` because of the potential for
*Undefined Behavior* (UB) using the map if the underlying file is subsequently modified, in or
out of process. Applications must consider the risk and take appropriate precautions when
using file-backed maps. Solutions such as file permissions, locks or process-private (e.g.
unlinked) files exist but are platform specific and limited.

[`map_anon()`]: MmapOptions::map_anon()
[`map()`]: MmapOptions::map()
[`map_mut()`]: MmapOptions::map_mut()
[`map_exec()`]: MmapOptions::map_exec()
[`map_copy()`]: MmapOptions::map_copy()
[`map_copy_read_only()`]: MmapOptions::map_copy_read_only()

**Methods:**

- `fn new() -> MmapOptions` - Creates a new set of options for configuring and creating a memory map.
- `fn offset(self: & mut Self, offset: u64) -> & mut Self` - Configures the memory map to start at byte `offset` from the beginning of the file.
- `fn len(self: & mut Self, len: usize) -> & mut Self` - Configures the created memory mapped buffer to be `len` bytes long.
- `fn stack(self: & mut Self) -> & mut Self` - Configures the anonymous memory map to be suitable for a process or thread stack.
- `fn huge(self: & mut Self, page_bits: Option<u8>) -> & mut Self` - Configures the anonymous memory map to be allocated using huge pages.
- `fn populate(self: & mut Self) -> & mut Self` - Populate (prefault) page tables for a mapping.
- `fn no_reserve_swap(self: & mut Self) -> & mut Self` - Do not reserve swap space for the memory map.
- `fn no_probe_handle(self: & mut Self) -> & mut Self` - Do not probe the file handle for the widest supported protection
- `fn map<T>(self: &Self, file: T) -> std::io::Result<Mmap>` - Creates a read-only memory map backed by a file.
- `fn map_exec<T>(self: &Self, file: T) -> std::io::Result<Mmap>` - Creates a readable and executable memory map backed by a file.
- `fn map_mut<T>(self: &Self, file: T) -> std::io::Result<MmapMut>` - Creates a writeable memory map backed by a file.
- `fn map_copy<T>(self: &Self, file: T) -> std::io::Result<MmapMut>` - Creates a copy-on-write memory map backed by a file.
- `fn map_copy_read_only<T>(self: &Self, file: T) -> std::io::Result<Mmap>` - Creates a copy-on-write read-only memory map backed by a file.
- `fn map_if_safe<T>(self: &Self, file: T) -> Result<Mmap, MapIfSafeError>` - Creates a read-only memory map backed by a file, after
- `fn map_anon(self: &Self) -> std::io::Result<MmapMut>` - Creates an anonymous memory map.
- `fn map_raw<T>(self: &Self, file: T) -> std::io::Result<MmapRaw>` - Creates a raw memory map.
- `fn map_raw_read_only<T>(self: &Self, file: T) -> std::io::Result<MmapRaw>` - Creates a read-only raw memory map

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## memmap2::MmapRaw

*Struct*

A handle to a raw memory mapped buffer.

This struct never hands out references to its interior, only raw pointers.
This can be helpful when creating shared memory maps between untrusted processes.

For the safety concerns that arise when converting these raw pointers to references,
see the [`Mmap`] safety documentation.

**Methods:**

- `fn map_raw<T>(file: T) -> std::io::Result<MmapRaw>` - Creates a writeable memory map backed by a file.
- `fn as_ptr(self: &Self) -> *const u8` - Returns a raw pointer to the memory mapped file.
- `fn as_mut_ptr(self: &Self) -> *mut u8` - Returns an unsafe mutable pointer to the memory mapped file.
- `fn len(self: &Self) -> usize` - Returns the length in bytes of the memory map.
- `fn flush(self: &Self) -> std::io::Result<()>` - Flushes outstanding memory map modifications to disk.
- `fn flush_async(self: &Self) -> std::io::Result<()>` - Asynchronously flushes outstanding memory map modifications to disk.
- `fn flush_range(self: &Self, offset: usize, len: usize) -> std::io::Result<()>` - Flushes outstanding memory map modifications in the range to disk.
- `fn flush_async_range(self: &Self, offset: usize, len: usize) -> std::io::Result<()>` - Asynchronously flushes outstanding memory map modifications in the range to disk.

**Trait Implementations:**

- **From**
  - `fn from(value: MmapMut) -> Self`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut fmt::Formatter) -> fmt::Result`
- **From**
  - `fn from(value: Mmap) -> Self`



## memmap2::MmapRawDescriptor

*Struct*

**Tuple Struct**: `()`



