**bitvec > store**

# Module: store

## Contents

**Traits**

- [`BitStore`](#bitstore) - # Bit Storage

---

## bitvec::store::BitStore

*Trait*

# Bit Storage

This trait drives `bitvec`’s ability to view memory as a collection of discrete
bits. It combines awareness of storage element width, memory-bus access
requirements, element contention, and buffer management, into a type-system
graph that the rest of the crate can use to abstract away concerns about memory
representation or access rules.

It is responsible for extending the standard Rust `&`/`&mut` shared/exclusion
rules to apply to individual bits while avoiding violating those rules when
operating on real memory so that Rust and LLVM cannot find fault with the object
code it produces.

## Implementors

This is implemented on three type families:

- all [`BitRegister`] raw integer fundamentals
- all [`Cell`] wrappers of them
- all [atomic] variants of them

The [`BitSlice`] region, and all structures composed atop it, can be built out
of regions of memory that have this trait implementation.

## Associated Types

The associated types attached to each implementation create a closed graph of
type transitions used to manage alias conditions. When a bit-slice region
determines that an aliasing or unaliasing event has occurred, it transitions
along the type graph in order to maintain correct operations in memory. The
methods that cause type transitions can be found in [`BitSlice`] and [`domain`].

[`BitRegister`]: crate::mem::BitRegister
[`BitSlice`]: crate::slice::BitSlice
[`Cell`]: core::cell::Cell
[`domain`]: crate::domain
[atomic]: core::sync::atomic

**Methods:**

- `Mem`: The element type used in the memory region underlying a `BitSlice`. It
- `Access`: A type that selects the appropriate load/store instructions when
- `Alias`: A sibling `BitStore` implementor that is known to be alias-safe. It is
- `Unalias`: The inverse of `::Alias`. It is used when a `BitSlice` removes the
- `ZERO`: The zero constant.
- `new`: Wraps a raw memory value as a `BitStore` type.
- `load_value`: Loads a value out of the memory system according to the `::Access`
- `store_value`: Stores a value into the memory system. This is only called when there
- `get_bit`: Reads a single bit out of the memory system according to the `::Access`
- `ALIGNED_TO_SIZE`: All implementors are required to have their alignment match their size.
- `ALIAS_WIDTH`: All implementors are required to have `Self` and `Self::Alias` be equal



