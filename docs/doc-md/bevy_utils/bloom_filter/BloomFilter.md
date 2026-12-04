**bevy_utils > bloom_filter > BloomFilter**

# Module: bloom_filter::BloomFilter

## Contents

**Functions**

- [`contains`](#contains) - Checks if the filter might contain the value.
- [`insert`](#insert) - Inserts a value into the filter.

---

## bevy_utils::bloom_filter::BloomFilter::contains

*Function*

Checks if the filter might contain the value.

```rust
fn contains<impl Hash>(self: &Self, item: &impl Trait) -> bool
```



## bevy_utils::bloom_filter::BloomFilter::insert

*Function*

Inserts a value into the filter.

```rust
fn insert<impl Hash>(self: & mut Self, item: &impl Trait)
```



