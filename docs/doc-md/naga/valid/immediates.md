**naga > valid > immediates**

# Module: valid::immediates

## Contents

**Structs**

- [`ImmediateSlots`](#immediateslots) - A bitmask, tracking which 4-byte slots have been written via `set_immediates`.

---

## naga::valid::immediates::ImmediateSlots

*Struct*

A bitmask, tracking which 4-byte slots have been written via `set_immediates`.
Bit N corresponds to bytes [N*4 .. N*4+4).

**Tuple Struct**: `()`

**Methods:**

- `fn from_raw(raw: u64) -> Self`
- `fn from_range(offset: u32, size_bytes: u32) -> Self` - Compute the bitmask for a byte range [offset .. offset + size_bytes).
- `fn from_type(ty: &crate::TypeInner, offset: u32, types: &crate::UniqueArena<crate::Type>, gctx: crate::proc::GlobalCtx) -> Self` - Compute the slots occupied by a type at a given byte offset,
- `fn contains(self: Self, other: Self) -> bool` - Returns true if `self` contains all bits in `other`.
- `fn difference(self: Self, other: Self) -> Self` - Returns the bits in `self` that are not set in `other`.
- `fn size_for_module(module: &crate::Module) -> u32` - Returns the byte size of the `var<immediate>` type in a module.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: Self)`
- **BitOr**
  - `fn bitor(self: Self, rhs: Self) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



