**rand_distr > weighted > weighted_alias**

# Module: weighted::weighted_alias

## Contents

**Structs**

- [`WeightedAliasIndex`](#weightedaliasindex) - A distribution using weighted sampling to pick a discretely selected item.

**Traits**

- [`AliasableWeight`](#aliasableweight) - Weight bound for [`WeightedAliasIndex`]

---

## rand_distr::weighted::weighted_alias::AliasableWeight

*Trait*

Weight bound for [`WeightedAliasIndex`]

Currently no guarantees on the correctness of [`WeightedAliasIndex`] are
given for custom implementations of this trait.

**Methods:**

- `MAX`: Maximum number representable by `Self`.
- `ZERO`: Element of `Self` equivalent to 0.
- `try_from_u32_lossy`: Produce an instance of `Self` from a `u32` value, or return `None` if
- `sum`: Sums all values in slice `values`.



## rand_distr::weighted::weighted_alias::WeightedAliasIndex

*Struct*

A distribution using weighted sampling to pick a discretely selected item.

Sampling a [`WeightedAliasIndex<W>`] distribution returns the index of a randomly
selected element from the vector used to create the [`WeightedAliasIndex<W>`].
The chance of a given element being picked is proportional to the value of
the element. The weights can have any type `W` for which a implementation of
[`AliasableWeight`] exists.

# Performance

Given that `n` is the number of items in the vector used to create an
[`WeightedAliasIndex<W>`], it will require `O(n)` amount of memory.
More specifically it takes up some constant amount of memory plus
the vector used to create it and a [`Vec<u32>`] with capacity `n`.

Time complexity for the creation of a [`WeightedAliasIndex<W>`] is `O(n)`.
Sampling is `O(1)`, it makes a call to [`Uniform<u32>::sample`] and a call
to [`Uniform<W>::sample`].

# Example

```
use rand_distr::weighted::WeightedAliasIndex;
use rand::prelude::*;

let choices = vec!['a', 'b', 'c'];
let weights = vec![2, 1, 1];
let dist = WeightedAliasIndex::new(weights).unwrap();
let mut rng = rand::rng();
for _ in 0..100 {
    // 50% chance to print 'a', 25% chance to print 'b', 25% chance to print 'c'
    println!("{}", choices[dist.sample(&mut rng)]);
}

let items = [('a', 0), ('b', 3), ('c', 7)];
let dist2 = WeightedAliasIndex::new(items.iter().map(|item| item.1).collect()).unwrap();
for _ in 0..100 {
    // 0% chance to print 'a', 30% chance to print 'b', 70% chance to print 'c'
    println!("{}", items[dist2.sample(&mut rng)].0);
}
```

[`WeightedAliasIndex<W>`]: WeightedAliasIndex
[`Vec<u32>`]: Vec
[`Uniform<u32>::sample`]: Distribution::sample
[`Uniform<W>::sample`]: Distribution::sample

**Generic Parameters:**
- W

**Methods:**

- `fn new(weights: Vec<W>) -> Result<Self, Error>` - Creates a new [`WeightedAliasIndex`].
- `fn weights(self: &Self) -> Vec<W>` - Reconstructs and returns the original weights used to create the distribution.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Distribution**
  - `fn sample<R>(self: &Self, rng: & mut R) -> usize`
- **Clone**
  - `fn clone(self: &Self) -> Self`



