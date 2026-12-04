**rand_core > block > BlockRng**

# Module: block::BlockRng

## Contents

**Functions**

- [`next_word`](#next_word) - Generate the next word (e.g. `u32`)
- [`remaining_results`](#remaining_results) - Access the unused part of the results buffer

---

## rand_core::block::BlockRng::next_word

*Function*

Generate the next word (e.g. `u32`)

```rust
fn next_word(self: & mut Self) -> W
```



## rand_core::block::BlockRng::remaining_results

*Function*

Access the unused part of the results buffer

The length of the returned slice is guaranteed to be less than the
length of `<Self as Generator>::Output` (i.e. less than `N` where
`Output = [W; N]`).

This is a low-level interface intended for serialization.
Results are not marked as consumed.

```rust
fn remaining_results(self: &Self) -> &[W]
```



