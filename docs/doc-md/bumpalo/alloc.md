**bumpalo > alloc**

# Module: alloc

## Contents

**Structs**

- [`AllocErr`](#allocerr) - The `AllocErr` error indicates an allocation failure

---

## bumpalo::alloc::AllocErr

*Struct*

The `AllocErr` error indicates an allocation failure
that may be due to resource exhaustion or to
something wrong when combining the given input arguments with this
allocator.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



