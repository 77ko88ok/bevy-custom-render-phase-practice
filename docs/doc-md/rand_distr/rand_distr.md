**rand_distr**

# Module: rand_distr

## Contents

**Modules**

- [`multi`](#multi) - Contains Multi-dimensional distributions.
- [`weighted`](#weighted) - Weighted (index) sampling

---

## Module: multi

Contains Multi-dimensional distributions.

The trait [`MultiDistribution`] supports multi-dimensional sampling without
allocating a [`Vec`](std::vec::Vec) for each sample.
[`ConstMultiDistribution`] is an extension for distributions with constant
dimension.

Multi-dimensional distributions implement `MultiDistribution<T>` and (where
the dimension is fixed) `ConstMultiDistribution<T>` for some scalar type
`T`. They may also implement `Distribution<Vec<T>>` and (where the
dimension, `N`, is fixed) `Distribution<[T; N]>`.



## Module: weighted

Weighted (index) sampling

This module is a superset of [`rand::distr::weighted`].

Multiple implementations of weighted index sampling are provided:

-   [`WeightedIndex`] (a re-export from [`rand`]) supports fast construction
    and `O(log N)` sampling over `N` weights.
    It also supports updating weights with `O(N)` time.
-   [`WeightedAliasIndex`] supports `O(1)` sampling, but due to high
    construction time many samples are required to outperform [`WeightedIndex`].
-   [`WeightedTreeIndex`] supports `O(log N)` sampling and
    update/insertion/removal of weights with `O(log N)` time.



