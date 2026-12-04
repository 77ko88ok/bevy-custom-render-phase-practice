**rand_distr > weighted > weighted_tree > WeightedTreeIndex**

# Module: weighted::weighted_tree::WeightedTreeIndex

## Contents

**Functions**

- [`is_valid`](#is_valid) - Returns `true` if we can sample.

---

## rand_distr::weighted::weighted_tree::WeightedTreeIndex::is_valid

*Function*

Returns `true` if we can sample.

This is the case if the total weight of the tree is greater than zero.

```rust
fn is_valid(self: &Self) -> bool
```



