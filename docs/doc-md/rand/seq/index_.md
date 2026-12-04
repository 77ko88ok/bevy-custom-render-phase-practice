**rand > seq > index_**

# Module: seq::index_

## Contents

**Enums**

- [`IndexVec`](#indexvec) - A vector of indices.
- [`IndexVecIntoIter`](#indexvecintoiter) - Return type of `IndexVec::into_iter`.
- [`IndexVecIter`](#indexveciter) - Return type of `IndexVec::iter`.

**Functions**

- [`sample`](#sample) - Randomly sample exactly `amount` distinct indices from `0..length`, and
- [`sample_weighted`](#sample_weighted) - Randomly sample `amount` distinct indices from `0..length`

---

## rand::seq::index_::IndexVec

*Enum*

A vector of indices.

Multiple internal representations are possible.

**Methods:**

- `fn len(self: &Self) -> usize` - Returns the number of indices
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the length is 0.
- `fn index(self: &Self, index: usize) -> usize` - Return the value at the given `index`.
- `fn into_vec(self: Self) -> Vec<usize>` - Return result as a `Vec<usize>`. Conversion may or may not be trivial.
- `fn iter(self: &Self) -> IndexVecIter` - Iterate over the indices as a sequence of `usize` values

**Trait Implementations:**

- **From**
  - `fn from(v: Vec<u32>) -> Self`
- **IntoIterator**
  - `fn into_iter(self: Self) -> IndexVecIntoIter` - Convert into an iterator over the indices as a sequence of `usize` values
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(v: Vec<u64>) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &IndexVec) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## rand::seq::index_::IndexVecIntoIter

*Enum*

Return type of `IndexVec::into_iter`.

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## rand::seq::index_::IndexVecIter

*Enum*

Return type of `IndexVec::iter`.

**Generic Parameters:**
- 'a

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<usize>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## rand::seq::index_::sample

*Function*

Randomly sample exactly `amount` distinct indices from `0..length`, and
return them in random order (fully shuffled).

This method is used internally by the slice sampling methods, but it can
sometimes be useful to have the indices themselves so this is provided as
an alternative.

The implementation used is not specified; we automatically select the
fastest available algorithm for the `length` and `amount` parameters
(based on detailed profiling on an Intel Haswell CPU). Roughly speaking,
complexity is `O(amount)`, except that when `amount` is small, performance
is closer to `O(amount^2)`, and when `length` is close to `amount` then
`O(length)`.

Note that performance is significantly better over `u32` indices than over
`u64` indices. Because of this we hide the underlying type behind an
abstraction, `IndexVec`.

If an allocation-free `no_std` function is required, it is suggested
to adapt the internal `sample_floyd` implementation.

Panics if `amount > length`.

```rust
fn sample<R>(rng: & mut R, length: usize, amount: usize) -> IndexVec
```



## rand::seq::index_::sample_weighted

*Function*

Randomly sample `amount` distinct indices from `0..length`

The result may contain less than `amount` indices if insufficient non-zero
weights are available. Results are returned in an arbitrary order (there is
no guarantee of shuffling or ordering).

Function `weight` is called once for each index to provide weights.

This method is used internally by the slice sampling methods, but it can
sometimes be useful to have the indices themselves so this is provided as
an alternative.

Error cases:
-   [`WeightError::InvalidWeight`] when a weight is not-a-number or negative,
    or when infinite weights fill the reservoir before all elements have
    been processed (this always happens with more than `amount` infinite
    weights, and may also happen with exactly `amount`, depending on order).

This implementation uses `O(length + amount)` space and `O(length)` time.

```rust
fn sample_weighted<R, F, X>(rng: & mut R, length: usize, weight: F, amount: usize) -> Result<IndexVec, super::WeightError>
```



