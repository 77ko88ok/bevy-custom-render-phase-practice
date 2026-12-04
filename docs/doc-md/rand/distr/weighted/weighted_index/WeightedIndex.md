**rand > distr > weighted > weighted_index > WeightedIndex**

# Module: distr::weighted::weighted_index::WeightedIndex

## Contents

**Functions**

- [`new`](#new) - Creates a new a `WeightedIndex` [`Distribution`] using the values
- [`update_weights`](#update_weights) - Update a subset of weights, without changing the number of weights.

---

## rand::distr::weighted::weighted_index::WeightedIndex::new

*Function*

Creates a new a `WeightedIndex` [`Distribution`] using the values
in `weights`. The weights can use any type `X` for which an
implementation of [`Uniform<X>`] exists.

Error cases:
-   [`Error::InvalidInput`] when the iterator `weights` is empty.
-   [`Error::InvalidWeight`] when a weight is not-a-number or negative.
-   [`Error::InsufficientNonZero`] when the sum of all weights is zero.
-   [`Error::Overflow`] when the sum of all weights overflows.

[`Uniform<X>`]: crate::distr::uniform::Uniform

```rust
fn new<I>(weights: I) -> Result<WeightedIndex<X>, Error>
```



## rand::distr::weighted::weighted_index::WeightedIndex::update_weights

*Function*

Update a subset of weights, without changing the number of weights.

`new_weights` must be sorted by the index.

Using this method instead of `new` might be more efficient if only a small number of
weights is modified. No allocations are performed, unless the weight type `X` uses
allocation internally.

In case of error, `self` is not modified. Error cases:
-   [`Error::InvalidInput`] when `new_weights` are not ordered by
    index or an index is too large.
-   [`Error::InvalidWeight`] when a weight is not-a-number or negative.
-   [`Error::InsufficientNonZero`] when the sum of all weights is zero.
    Note that due to floating-point loss of precision, this case is not
    always correctly detected; usage of a fixed-point weight type may be
    preferred.
-   [`Error::Overflow`] when the sum of all weights overflows.

Updates take `O(N)` time. If you need to frequently update weights, consider
[`rand_distr::weighted_tree`](https://docs.rs/rand_distr/*/rand_distr/weighted_tree/index.html)
as an alternative where an update is `O(log N)`.

```rust
fn update_weights(self: & mut Self, new_weights: &[(usize, &X)]) -> Result<(), Error>
```



