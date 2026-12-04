**encase > core > rw**

# Module: core::rw

## Contents

**Structs**

- [`EnlargeError`](#enlargeerror)
- [`ReadContext`](#readcontext)
- [`Reader`](#reader)
- [`WriteContext`](#writecontext)
- [`Writer`](#writer)

**Enums**

- [`Error`](#error)

**Traits**

- [`BufferMut`](#buffermut)
- [`BufferRef`](#bufferref)

**Type Aliases**

- [`Result`](#result)

---

## encase::core::rw::BufferMut

*Trait*

**Methods:**

- `capacity`
- `write`
- `write_slice`
- `try_enlarge`



## encase::core::rw::BufferRef

*Trait*

**Methods:**

- `len`
- `read`
- `read_slice`



## encase::core::rw::EnlargeError

*Struct*

**Unit Struct**

**Traits:** Copy, Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(_: alloc::collections::TryReserveError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## encase::core::rw::Error

*Enum*

**Variants:**
- `BufferTooSmall{ expected: u64, found: u64 }`

**Traits:** Copy, Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## encase::core::rw::ReadContext

*Struct*

**Fields:**
- `rts_array_max_el_to_read: Option<u32>` - max elements to read into the contained runtime sized array



## encase::core::rw::Reader

*Struct*

**Generic Parameters:**
- B

**Fields:**
- `ctx: ReadContext`

**Methods:**

- `fn new<T>(buffer: B, offset: usize) -> Result<Self>`
- `fn advance(self: & mut Self, amount: usize)`
- `fn read<const N>(self: & mut Self) -> &[u8; N]`
- `fn read_slice(self: & mut Self, val: & mut [u8])`
- `fn remaining(self: &Self) -> usize`



## encase::core::rw::Result

*Type Alias*: `core::result::Result<T, Error>`



## encase::core::rw::WriteContext

*Struct*

**Fields:**
- `rts_array_length: Option<u32>` - length of the contained runtime sized array



## encase::core::rw::Writer

*Struct*

**Generic Parameters:**
- B

**Fields:**
- `ctx: WriteContext`

**Methods:**

- `fn new<T>(data: &T, buffer: B, offset: usize) -> Result<Self>`
- `fn advance(self: & mut Self, amount: usize)`
- `fn write<const N>(self: & mut Self, val: &[u8; N])`
- `fn write_slice(self: & mut Self, val: &[u8])`



