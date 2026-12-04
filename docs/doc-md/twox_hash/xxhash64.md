**twox_hash > xxhash64**

# Module: xxhash64

## Contents

**Structs**

- [`Hasher`](#hasher) - Calculates the 64-bit hash.
- [`State`](#state) - Constructs [`Hasher`][] for multiple hasher instances.

---

## twox_hash::xxhash64::Hasher

*Struct*

Calculates the 64-bit hash.

**Methods:**

- `fn oneshot(seed: u64, data: &[u8]) -> u64` - Hash all data at once. If you can use this function, you may
- `fn with_seed(seed: u64) -> Self` - Constructs the hasher with an initial seed.
- `fn seed(self: &Self) -> u64` - The seed this hasher was created with.
- `fn total_len(self: &Self) -> u64` - The total number of bytes hashed.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hasher**
  - `fn write(self: & mut Self, data: &[u8])`
  - `fn finish(self: &Self) -> u64`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



## twox_hash::xxhash64::State

*Struct*

Constructs [`Hasher`][] for multiple hasher instances.

**Tuple Struct**: `()`

**Methods:**

- `fn with_seed(seed: u64) -> Self` - Constructs the hasher with an initial seed.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **BuildHasher**
  - `fn build_hasher(self: &Self) -> <Self as >::Hasher`



