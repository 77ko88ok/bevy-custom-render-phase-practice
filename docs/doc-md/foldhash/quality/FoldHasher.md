**foldhash > quality > FoldHasher**

# Module: quality::FoldHasher

## Contents

**Functions**

- [`with_seed`](#with_seed) - Initializes this [`FoldHasher`] with the given per-hasher seed and

---

## foldhash::quality::FoldHasher::with_seed

*Function*

Initializes this [`FoldHasher`] with the given per-hasher seed and
[`SharedSeed`].

```rust
fn with_seed(per_hasher_seed: u64, shared_seed: &SharedSeed) -> FoldHasher
```



