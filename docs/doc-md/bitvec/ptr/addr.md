**bitvec > ptr > addr**

# Module: ptr::addr

## Contents

**Structs**

- [`MisalignError`](#misalignerror) - The error produced when an address is insufficiently aligned to the width of

**Functions**

- [`check_alignment`](#check_alignment) - Ensures that an address is well-aligned to its referent type width.

---

## bitvec::ptr::addr::MisalignError

*Struct*

The error produced when an address is insufficiently aligned to the width of
its type.

**Generic Parameters:**
- T

**Traits:** Error, Eq, Sync, Copy, Send

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bitvec::ptr::addr::check_alignment

*Function*

Ensures that an address is well-aligned to its referent type width.

```rust
fn check_alignment<M, T>(addr: wyz::Address<M, T>) -> Result<wyz::Address<M, T>, MisalignError<T>>
```



