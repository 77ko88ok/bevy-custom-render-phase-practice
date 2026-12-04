**sysinfo > common**

# Module: common

## Contents

**Structs**

- [`DiskUsage`](#diskusage) - Type containing read and written bytes.
- [`Gid`](#gid) - A group id wrapping a platform specific type.
- [`Uid`](#uid) - A user id wrapping a platform specific type.

---

## sysinfo::common::DiskUsage

*Struct*

Type containing read and written bytes.

It is returned by [`Process::disk_usage`][crate::Process::disk_usage] and [`Disk::usage`][crate::Disk::usage].

```ignore
```no_run
use sysinfo::{Disks, System};

let s = System::new_all();
for (pid, process) in s.processes() {
    let disk_usage = process.disk_usage();
    println!("[{}] read bytes   : new/total => {}/{} B",
        pid,
        disk_usage.read_bytes,
        disk_usage.total_read_bytes,
    );
    println!("[{}] written bytes: new/total => {}/{} B",
        pid,
        disk_usage.written_bytes,
        disk_usage.total_written_bytes,
    );
}

let disks = Disks::new_with_refreshed_list();
for disk in disks.list() {
    println!("[{:?}] disk usage: {:?}", disk.name(), disk.usage());
}
```

**Fields:**
- `total_written_bytes: u64` - Total number of written bytes.
- `written_bytes: u64` - Number of written bytes since the last refresh.
- `total_read_bytes: u64` - Total number of read bytes.
- `read_bytes: u64` - Number of read bytes since the last refresh.

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Default**
  - `fn default() -> Self`



## sysinfo::common::Gid

*Struct*

A group id wrapping a platform specific type.

**Tuple Struct**: `()`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **TryFrom**
  - `fn try_from(t: usize) -> Result<Self, <u32 as TryFrom>::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **FromStr**
  - `fn from_str(t: &str) -> Result<Self, <u32 as std::str::FromStr>::Err>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## sysinfo::common::Uid

*Struct*

A user id wrapping a platform specific type.

**Tuple Struct**: `()`

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **FromStr**
  - `fn from_str(t: &str) -> Result<Self, <Self as >::Err>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



