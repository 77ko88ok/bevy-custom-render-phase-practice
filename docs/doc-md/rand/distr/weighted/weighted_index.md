**rand > distr > weighted > weighted_index**

# Module: distr::weighted::weighted_index

## Contents

**Structs**

- [`WeightedIndex`](#weightedindex) - A distribution using weighted sampling of discrete items.
- [`WeightedIndexIter`](#weightedindexiter) - A lazy-loading iterator over the weights of a `WeightedIndex` distribution.

---

## rand::distr::weighted::weighted_index::WeightedIndex

*Struct*

A distribution using weighted sampling of discrete items.

Sampling a `WeightedIndex` distribution returns the index of a randomly
selected element from the iterator used when the `WeightedIndex` was
created. The chance of a given element being picked is proportional to the
weight of the element. The weights can use any type `X` for which an
implementation of [`Uniform<X>`] exists. The implementation guarantees that
elements with zero weight are never picked, even when the weights are
floating point numbers.

# Performance

Time complexity of sampling from `WeightedIndex` is `O(log N)` where
`N` is the number of weights.
See also [`rand_distr::weighted`] for alternative implementations supporting
potentially-faster sampling or a more easily modifiable tree structure.

A `WeightedIndex<X>` contains a `Vec<X>` and a [`Uniform<X>`] and so its
size is the sum of the size of those objects, possibly plus some alignment.

Creating a `WeightedIndex<X>` will allocate enough space to hold `N - 1`
weights of type `X`, where `N` is the number of weights. However, since
`Vec` doesn't guarantee a particular growth strategy, additional memory
might be allocated but not used. Since the `WeightedIndex` object also
contains an instance of `X::Sampler`, this might cause additional allocations,
though for primitive types, [`Uniform<X>`] doesn't allocate any memory.

Sampling from `WeightedIndex` will result in a single call to
`Uniform<X>::sample` (method of the [`Distribution`] trait), which typically
will request a single value from the underlying [`Rng`], though the
exact number depends on the implementation of `Uniform<X>::sample`.

# Example

```
use rand::prelude::*;
use rand::distr::weighted::WeightedIndex;

let choices = ['a', 'b', 'c'];
let weights = [2,   1,   1];
let dist = WeightedIndex::new(&weights).unwrap();
let mut rng = rand::rng();
for _ in 0..100 {
    // 50% chance to print 'a', 25% chance to print 'b', 25% chance to print 'c'
    println!("{}", choices[dist.sample(&mut rng)]);
}

let items = [('a', 0.0), ('b', 3.0), ('c', 7.0)];
let dist2 = WeightedIndex::new(items.iter().map(|item| item.1)).unwrap();
for _ in 0..100 {
    // 0% chance to print 'a', 30% chance to print 'b', 70% chance to print 'c'
    println!("{}", items[dist2.sample(&mut rng)].0);
}
```

[`Uniform<X>`]: crate::distr::Uniform
[`Rng`]: crate::Rng
[`rand_distr::weighted`]: https://docs.rs/rand_distr/latest/rand_distr/weighted/index.html

**Generic Parameters:**
- X

**Methods:**

- `fn weight(self: &Self, index: usize) -> Option<X>` - Returns the weight at the given index, if it exists.
- `fn weights(self: &Self) -> WeightedIndexIter<X>` - Returns a lazy-loading iterator containing the current weights of this distribution.
- `fn total_weight(self: &Self) -> X` - Returns the sum of all weights in this distribution.
- `fn new<I>(weights: I) -> Result<WeightedIndex<X>, Error>` - Creates a new a `WeightedIndex` [`Distribution`] using the values
- `fn update_weights(self: & mut Self, new_weights: &[(usize, &X)]) -> Result<(), Error>` - Update a subset of weights, without changing the number of weights.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Distribution**
  - `fn sample<R>(self: &Self, rng: & mut R) -> usize`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## rand::distr::weighted::weighted_index::WeightedIndexIter

*Struct*

A lazy-loading iterator over the weights of a `WeightedIndex` distribution.
This is returned by [`WeightedIndex::weights`].

**Generic Parameters:**
- 'a
- X



