**bevy_utils > memory_size**

# Module: memory_size

## Contents

**Structs**

- [`MemorySize`](#memorysize) - The size of an object in memory, in bytes.

**Enums**

- [`MemoryUnit`](#memoryunit) - Common units for representing memory size.

---

## bevy_utils::memory_size::MemorySize

*Struct*

The size of an object in memory, in bytes.

The helper methods on this type use powers of 2 for conversions between units,
consistent with the standards for memory reporting.

While it would technically be more correct to use e.g.
"kibibytes" instead of "kilobytes", "mebibytes" instead of "megabytes", etc.,
the more common terms are used here for familiarity and discoverability.

**Tuple Struct**: `(u64)`

**Methods:**

- `fn new(bytes: usize) -> Self` - Creates a new [`MemorySize`] from the given number of bytes.
- `fn as_bytes(self: &Self) -> usize` - Returns the size in bytes, as a `usize`.
- `fn as_kilobytes(self: &Self) -> f64` - Returns the size in kilobytes.
- `fn as_megabytes(self: &Self) -> f64` - Returns the size in megabytes.
- `fn as_gigabytes(self: &Self) -> f64` - Returns the size in gigabytes.
- `fn as_terabytes(self: &Self) -> f64` - Returns the size in terabytes.
- `fn appropriate_unit(self: &Self) -> MemoryUnit` - Determine the appropriate unit for displaying the memory size.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_utils::memory_size::MemoryUnit

*Enum*

Common units for representing memory size.

Used for determining the most appropriate unit to display a [`MemorySize`].

**Variants:**
- `Bytes` - 8 bits
- `Kilobytes` - 1 kilobyte = 1024 bytes
- `Megabytes` - 1 megabyte = 1024 kilobytes
- `Gigabytes` - 1 gigabyte = 1024 megabytes
- `Terabytes` - 1 terabyte = 1024 gigabytes

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



