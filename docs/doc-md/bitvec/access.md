**bitvec > access**

# Module: access

## Contents

**Structs**

- [`BitSafeU16`](#bitsafeu16) - # Read-Only Shared-Mutable Handle
- [`BitSafeU32`](#bitsafeu32) - # Read-Only Shared-Mutable Handle
- [`BitSafeU64`](#bitsafeu64) - # Read-Only Shared-Mutable Handle
- [`BitSafeU8`](#bitsafeu8) - # Read-Only Shared-Mutable Handle
- [`BitSafeUsize`](#bitsafeusize) - # Read-Only Shared-Mutable Handle

**Traits**

- [`BitAccess`](#bitaccess) - # Bit-Level Access Instructions
- [`BitSafe`](#bitsafe) - # Read-Only Semivolatile Handle

---

## bitvec::access::BitAccess

*Trait*

# Bit-Level Access Instructions

This trait extends [`Radium`] in order to manipulate specific bits in an element
according to the crate’s logic. It drives all memory access instructions and is
responsible for translating the bit-selection logic of the [`index`] module into
real effects.

This is blanket-implemented on all types that permit shared-mutable memory
access via the [`radium`] crate. Its use is constrained in the [`store`] module.
It is required to be a publicly accessible symbol, as it is exported in other
traits, but it is a crate-internal item and is not part of the public API. Its
blanket implementation for `<R: Radium>` prevents any other implementations from
being written.

## Implementation and Safety Notes

This trait is automatically implemented for all types that implement `Radium`,
and relies exclusively on `Radium`’s API and implementations for its work. In
particular, `Radium` has no functions which operate on **pointers**: it
exclusively operates on memory through **references**. Since references must
always refer to initialized memory, `BitAccess` and, by extension, all APIs in
`bitvec` that touch memory, cannot be used to operate on uninitialized memory in
any way.

While you may *create* a `bitvec` pointer object that targets uninitialized
memory, you may not *dereference* it until the targeted memory has been wholly
initialized with integer values.

This restriction cannot be loosened without stable access to pointer-based
atomic intrinsics in the Rust standard library and corresponding updates to the
`Radium` trait.

Do not attempt to access uninitialized memory through `bitvec`. Doing so will
cause `bitvec` to produce references to uninitialized memory, which is undefined
behavior.

[`Radium`]: radium::Radium
[`index`]: crate::index
[`radium`]: radium
[`store`]: crate::store

**Methods:**

- `clear_bits`: Clears bits within a memory element to `0`.
- `set_bits`: Sets bits within a memory element to `1`.
- `invert_bits`: Inverts bits within a memory element.
- `write_bit`: Writes a value to one bit in a memory element, returning the previous
- `get_writers`: Gets the function that will write `value` into all bits under a mask.



## bitvec::access::BitSafe

*Trait*

# Read-Only Semivolatile Handle

This trait describes views of memory that are not permitted to modify the value
they reference, but must tolerate external modification to that value.
Implementors must tolerate shared-mutability behaviors, but are not allowed to
expose shared mutation APIs. They are permitted to modify the referent only
under `&mut` exclusive references.

This behavior enables an important aspect of the `bitvec` memory model when
working with memory elements that multiple [`&mut BitSlice`][0] references
touch: each `BitSlice` needs to be able to give the caller a view of the memory
element, but they also need to prevent modification of bits outside of their
span. This trait enables callers to view raw underlying memory without
improperly modifying memory that *other* `&mut BitSlice`s expect to be stable.

[0]: crate::slice::BitSlice

**Methods:**

- `Mem`: The element type being guarded against improper mutation.
- `Rad`: The memory-access type this guards.
- `ZERO`: The zero constant.
- `load`: Loads the value from memory, allowing for the possibility that other



## bitvec::access::BitSafeU16

*Struct*

# Read-Only Shared-Mutable Handle

This type marks a handle to a shared-mutable type that may be modified through
*other* handles, but cannot be modified through *this* one. It is used when a
[`BitSlice`] region has partial ownership of an element and wishes to expose the
entire underlying raw element to the user without granting them write
permissions.

Under the `feature = "atomic"` build setting, this uses `radium`’s best-effort
atomic alias; when this feature is disabled, it reverts to `Cell`.

[`BitSlice`]: crate::slice::BitSlice

**Trait Implementations:**

- **BitSafe**
  - `fn load(self: &Self) -> <Self as >::Mem`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **BitStore**
  - `fn new(value: <Self as >::Mem) -> Self`
  - `fn load_value(self: &Self) -> <Self as >::Mem`
  - `fn store_value(self: & mut Self, value: <Self as >::Mem)`



## bitvec::access::BitSafeU32

*Struct*

# Read-Only Shared-Mutable Handle

This type marks a handle to a shared-mutable type that may be modified through
*other* handles, but cannot be modified through *this* one. It is used when a
[`BitSlice`] region has partial ownership of an element and wishes to expose the
entire underlying raw element to the user without granting them write
permissions.

Under the `feature = "atomic"` build setting, this uses `radium`’s best-effort
atomic alias; when this feature is disabled, it reverts to `Cell`.

[`BitSlice`]: crate::slice::BitSlice

**Trait Implementations:**

- **BitSafe**
  - `fn load(self: &Self) -> <Self as >::Mem`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **BitStore**
  - `fn new(value: <Self as >::Mem) -> Self`
  - `fn load_value(self: &Self) -> <Self as >::Mem`
  - `fn store_value(self: & mut Self, value: <Self as >::Mem)`



## bitvec::access::BitSafeU64

*Struct*

# Read-Only Shared-Mutable Handle

This type marks a handle to a shared-mutable type that may be modified through
*other* handles, but cannot be modified through *this* one. It is used when a
[`BitSlice`] region has partial ownership of an element and wishes to expose the
entire underlying raw element to the user without granting them write
permissions.

Under the `feature = "atomic"` build setting, this uses `radium`’s best-effort
atomic alias; when this feature is disabled, it reverts to `Cell`.

[`BitSlice`]: crate::slice::BitSlice

**Trait Implementations:**

- **BitSafe**
  - `fn load(self: &Self) -> <Self as >::Mem`
- **BitStore**
  - `fn new(value: <Self as >::Mem) -> Self`
  - `fn load_value(self: &Self) -> <Self as >::Mem`
  - `fn store_value(self: & mut Self, value: <Self as >::Mem)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bitvec::access::BitSafeU8

*Struct*

# Read-Only Shared-Mutable Handle

This type marks a handle to a shared-mutable type that may be modified through
*other* handles, but cannot be modified through *this* one. It is used when a
[`BitSlice`] region has partial ownership of an element and wishes to expose the
entire underlying raw element to the user without granting them write
permissions.

Under the `feature = "atomic"` build setting, this uses `radium`’s best-effort
atomic alias; when this feature is disabled, it reverts to `Cell`.

[`BitSlice`]: crate::slice::BitSlice

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **BitStore**
  - `fn new(value: <Self as >::Mem) -> Self`
  - `fn load_value(self: &Self) -> <Self as >::Mem`
  - `fn store_value(self: & mut Self, value: <Self as >::Mem)`
- **BitSafe**
  - `fn load(self: &Self) -> <Self as >::Mem`



## bitvec::access::BitSafeUsize

*Struct*

# Read-Only Shared-Mutable Handle

This type marks a handle to a shared-mutable type that may be modified through
*other* handles, but cannot be modified through *this* one. It is used when a
[`BitSlice`] region has partial ownership of an element and wishes to expose the
entire underlying raw element to the user without granting them write
permissions.

Under the `feature = "atomic"` build setting, this uses `radium`’s best-effort
atomic alias; when this feature is disabled, it reverts to `Cell`.

[`BitSlice`]: crate::slice::BitSlice

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **BitSafe**
  - `fn load(self: &Self) -> <Self as >::Mem`
- **BitStore**
  - `fn new(value: <Self as >::Mem) -> Self`
  - `fn load_value(self: &Self) -> <Self as >::Mem`
  - `fn store_value(self: & mut Self, value: <Self as >::Mem)`



