**anstream > adapter > wincon**

# Module: adapter::wincon

## Contents

**Structs**

- [`WinconBytes`](#winconbytes) - Incrementally convert to wincon calls for non-contiguous data
- [`WinconBytesIter`](#winconbytesiter) - See [`WinconBytes`]

---

## anstream::adapter::wincon::WinconBytes

*Struct*

Incrementally convert to wincon calls for non-contiguous data

**Methods:**

- `fn new() -> Self` - Initial state
- `fn extract_next<'s>(self: &'s  mut Self, bytes: &'s [u8]) -> WinconBytesIter<'s>` - Strip the next segment of data

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## anstream::adapter::wincon::WinconBytesIter

*Struct*

See [`WinconBytes`]

**Generic Parameters:**
- 's

**Traits:** Eq

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



