**hashbrown**

# Module: hashbrown

## Contents

**Modules**

- [`hash_map`](#hash_map) - A hash map implemented with quadratic probing and SIMD lookup.
- [`hash_set`](#hash_set) - A hash set implemented as a `HashMap` where the value is `()`.
- [`hash_table`](#hash_table) - A hash table implemented with quadratic probing and SIMD lookup.

**Enums**

- [`TryReserveError`](#tryreserveerror) - The error type for `try_reserve` methods.

---

## hashbrown::TryReserveError

*Enum*

The error type for `try_reserve` methods.

**Variants:**
- `CapacityOverflow` - Error due to the computed capacity exceeding the collection's maximum
- `AllocError{ layout: alloc::alloc::Layout }` - The memory allocator returned an error

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## Module: hash_map

A hash map implemented with quadratic probing and SIMD lookup.



## Module: hash_set

A hash set implemented as a `HashMap` where the value is `()`.



## Module: hash_table

A hash table implemented with quadratic probing and SIMD lookup.



