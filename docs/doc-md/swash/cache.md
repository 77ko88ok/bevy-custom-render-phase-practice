**swash > cache**

# Module: cache

## Contents

**Structs**

- [`CacheKey`](#cachekey) - Uniquely generated value for identifying and caching fonts.

---

## swash::cache::CacheKey

*Struct*

Uniquely generated value for identifying and caching fonts.

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Generates a new cache key.
- `fn value(self: Self) -> u64` - Returns the underlying value of the key.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



