**bitvec > ptr > span**

# Module: ptr::span

## Contents

**Enums**

- [`BitSpanError`](#bitspanerror) - An error produced when creating `BitSpan` encoded references.

---

## bitvec::ptr::span::BitSpanError

*Enum*

An error produced when creating `BitSpan` encoded references.

**Generic Parameters:**
- T

**Variants:**
- `Null(wyz::NullPtrError)` - A null pointer was provided.
- `Misaligned(super::MisalignError<T>)` - The base element pointer is not aligned.
- `TooLong(usize)` - The requested length exceeds the `BitSpan` length ceiling.
- `TooHigh(*const T)` - The requested address is too high, and wraps to zero.

**Traits:** Send, Error, Eq, Sync, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **From**
  - `fn from(err: BitPtrError<T>) -> Self`
- **From**
  - `fn from(err: MisalignError<T>) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



