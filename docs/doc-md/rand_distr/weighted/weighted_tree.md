**rand_distr > weighted > weighted_tree**

# Module: weighted::weighted_tree

## Contents

**Structs**

- [`WeightedTreeIndex`](#weightedtreeindex) - A distribution using weighted sampling to pick a discretely selected item.

---

## rand_distr::weighted::weighted_tree::WeightedTreeIndex

*Struct*

A distribution using weighted sampling to pick a discretely selected item.

Sampling a [`WeightedTreeIndex<W>`] distribution returns the index of a randomly
selected element from the vector used to create the [`WeightedTreeIndex<W>`].
The chance of a given element being picked is proportional to the value of
the element. The weights can have any type `W` for which an implementation of
[`Weight`] exists.

# Key differences

The main distinction between [`WeightedTreeIndex<W>`] and [`WeightedIndex<W>`]
lies in the internal representation of weights. In [`WeightedTreeIndex<W>`],
weights are structured as a tree, which is optimized for frequent updates of the weights.

# Caution: Floating point types

When utilizing [`WeightedTreeIndex<W>`] with floating point types (such as f32 or f64),
exercise caution due to the inherent nature of floating point arithmetic. Floating point types
are susceptible to numerical rounding errors. Since operations on floating point weights are
repeated numerous times, rounding errors can accumulate, potentially leading to noticeable
deviations from the expected behavior.

Ideally, use fixed point or integer types whenever possible.

# Performance

A [`WeightedTreeIndex<W>`] with `n` elements requires `O(n)` memory.

Time complexity for the operations of a [`WeightedTreeIndex<W>`] are:
* Constructing: Building the initial tree from an iterator of weights takes `O(n)` time.
* Sampling: Choosing an index (traversing down the tree) requires `O(log n)` time.
* Weight Update: Modifying a weight (traversing up the tree), requires `O(log n)` time.
* Weight Addition (Pushing): Adding a new weight (traversing up the tree), requires `O(log n)` time.
* Weight Removal (Popping): Removing a weight (traversing up the tree), requires `O(log n)` time.

# Example

```
use rand_distr::weighted::WeightedTreeIndex;
use rand::prelude::*;

let choices = vec!['a', 'b', 'c'];
let weights = vec![2, 0];
let mut dist = WeightedTreeIndex::new(&weights).unwrap();
dist.push(1).unwrap();
dist.update(1, 1).unwrap();
let mut rng = rand::rng();
let mut samples = [0; 3];
for _ in 0..100 {
    // 50% chance to print 'a', 25% chance to print 'b', 25% chance to print 'c'
    let i = dist.sample(&mut rng);
    samples[i] += 1;
}
println!("Results: {:?}", choices.iter().zip(samples.iter()).collect::<Vec<_>>());
```

[`WeightedTreeIndex<W>`]: WeightedTreeIndex
[`WeightedIndex<W>`]: super::WeightedIndex

**Generic Parameters:**
- W

**Methods:**

- `fn new<I>(weights: I) -> Result<Self, Error>` - Creates a new [`WeightedTreeIndex`] from a slice of weights.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the tree contains no weights.
- `fn len(self: &Self) -> usize` - Returns the number of weights.
- `fn is_valid(self: &Self) -> bool` - Returns `true` if we can sample.
- `fn get(self: &Self, index: usize) -> W` - Gets the weight at an index.
- `fn pop(self: & mut Self) -> Option<W>` - Removes the last weight and returns it, or [`None`] if it is empty.
- `fn push(self: & mut Self, weight: W) -> Result<(), Error>` - Appends a new weight at the end.
- `fn update(self: & mut Self, index: usize, weight: W) -> Result<(), Error>` - Updates the weight at an index.
- `fn try_sample<R>(self: &Self, rng: & mut R) -> Result<usize, Error>` - Samples a randomly selected index from the weighted distribution.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Distribution**
  - `fn sample<R>(self: &Self, rng: & mut R) -> usize`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`



