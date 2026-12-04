**fnv**

# Module: fnv

## Contents

**Structs**

- [`FnvHasher`](#fnvhasher) - An implementation of the Fowler–Noll–Vo hash function.

**Type Aliases**

- [`FnvBuildHasher`](#fnvbuildhasher) - A builder for default FNV hashers.
- [`FnvHashMap`](#fnvhashmap) - A `HashMap` using a default FNV hasher.
- [`FnvHashSet`](#fnvhashset) - A `HashSet` using a default FNV hasher.

---

## fnv::FnvBuildHasher

*Type Alias*: `std::hash::BuildHasherDefault<FnvHasher>`

A builder for default FNV hashers.



## fnv::FnvHashMap

*Type Alias*: `std::collections::HashMap<K, V, FnvBuildHasher>`

A `HashMap` using a default FNV hasher.



## fnv::FnvHashSet

*Type Alias*: `std::collections::HashSet<T, FnvBuildHasher>`

A `HashSet` using a default FNV hasher.



## fnv::FnvHasher

*Struct*

An implementation of the Fowler–Noll–Vo hash function.

See the [crate documentation](index.html) for more details.

**Tuple Struct**: `()`

**Methods:**

- `fn with_key(key: u64) -> FnvHasher` - Create an FNV hasher starting with a state corresponding

**Trait Implementations:**

- **Hasher**
  - `fn finish(self: &Self) -> u64`
  - `fn write(self: & mut Self, bytes: &[u8])`
- **Default**
  - `fn default() -> FnvHasher`



