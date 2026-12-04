**bevy_utils > bloom_filter**

# Module: bloom_filter

## Contents

**Structs**

- [`BloomFilter`](#bloomfilter) - A Bloom filter, parameterized by number of `u64` segments `N` and number of hash functions `K`.

---

## bevy_utils::bloom_filter::BloomFilter

*Struct*

A Bloom filter, parameterized by number of `u64` segments `N` and number of hash functions `K`.

`N` should be based on how much you plan to insert into the filter.
`N * 64` should be at least the number of items you plan to insert.

`K` if how little you can tolerate false positives.
2, the default, should work for most uses. Increase `K` to reduce false positives,
at a pretty large compute cost.

# Examples

```
use bevy_utils::BloomFilter;

let mut filter = BloomFilter::<1>::new();
filter.insert(&"hello");
assert!(filter.contains(&"hello"));
assert!(!filter.contains(&"world"));
```

**Generic Parameters:**
- const N
- const K

**Methods:**

- `fn new() -> Self` - Creates a new, empty filter.
- `fn insert<impl Hash>(self: & mut Self, item: &impl Trait)` - Inserts a value into the filter.
- `fn contains<impl Hash>(self: &Self, item: &impl Trait) -> bool` - Checks if the filter might contain the value.
- `fn check_insert<impl Hash>(self: & mut Self, item: &impl Trait) -> bool` - Combined [`Self::contains`] and [`Self::insert`].

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



