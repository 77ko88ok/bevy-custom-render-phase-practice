**foldhash > fast > SeedableRandomState**

# Module: fast::SeedableRandomState

## Contents

**Functions**

- [`with_seed`](#with_seed) - Generates a [`SeedableRandomState`] with the given per-hasher seed

---

## foldhash::fast::SeedableRandomState::with_seed

*Function*

Generates a [`SeedableRandomState`] with the given per-hasher seed
and [`SharedSeed`].

```rust
fn with_seed(per_hasher_seed: u64, shared_seed: &'static SharedSeed) -> Self
```



