**foldhash > seed > SharedSeed**

# Module: seed::SharedSeed

## Contents

**Functions**

- [`global_fixed`](#global_fixed) - Returns the globally shared fixed [`SharedSeed`] as used
- [`global_random`](#global_random) - Returns the globally shared randomly initialized [`SharedSeed`] as used

---

## foldhash::seed::SharedSeed::global_fixed

*Function*

Returns the globally shared fixed [`SharedSeed`] as used
by [`FixedState`](crate::fast::FixedState).

```rust
fn global_fixed() -> &'static SharedSeed
```



## foldhash::seed::SharedSeed::global_random

*Function*

Returns the globally shared randomly initialized [`SharedSeed`] as used
by [`RandomState`](crate::fast::RandomState).

```rust
fn global_random() -> &'static SharedSeed
```



