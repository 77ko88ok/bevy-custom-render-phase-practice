**itertools > kmerge_impl**

# Module: kmerge_impl

## Contents

**Structs**

- [`KMergeBy`](#kmergeby) - An iterator adaptor that merges an abitrary number of base iterators
- [`KMergeByLt`](#kmergebylt)

**Functions**

- [`kmerge`](#kmerge) - Create an iterator that merges elements of the contained iterators using
- [`kmerge_by`](#kmerge_by) - Create an iterator that merges elements of the contained iterators.

**Traits**

- [`KMergePredicate`](#kmergepredicate)

**Type Aliases**

- [`KMerge`](#kmerge) - An iterator adaptor that merges an abitrary number of base iterators in ascending order.

---

## itertools::kmerge_impl::KMerge

*Type Alias*: `KMergeBy<I, KMergeByLt>`

An iterator adaptor that merges an abitrary number of base iterators in ascending order.
If all base iterators are sorted (ascending), the result is sorted.

Iterator element type is `I::Item`.

See [`.kmerge()`](crate::Itertools::kmerge) for more information.



## itertools::kmerge_impl::KMergeBy

*Struct*

An iterator adaptor that merges an abitrary number of base iterators
according to an ordering function.

Iterator element type is `I::Item`.

See [`.kmerge_by()`](crate::Itertools::kmerge_by) for more
information.

**Generic Parameters:**
- I
- F

**Traits:** FusedIterator

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut ::std::fmt::Formatter) -> ::std::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## itertools::kmerge_impl::KMergeByLt

*Struct*

**Unit Struct**



## itertools::kmerge_impl::KMergePredicate

*Trait*

**Methods:**

- `kmerge_pred`



## itertools::kmerge_impl::kmerge

*Function*

Create an iterator that merges elements of the contained iterators using
the ordering function.

[`IntoIterator`] enabled version of [`Itertools::kmerge`](crate::Itertools::kmerge).

```
use itertools::kmerge;

for elt in kmerge(vec![vec![0, 2, 4], vec![1, 3, 5], vec![6, 7]]) {
    /* loop body */
    # let _ = elt;
}
```

```rust
fn kmerge<I>(iterable: I) -> KMerge<<<I as >::Item as IntoIterator>::IntoIter>
```



## itertools::kmerge_impl::kmerge_by

*Function*

Create an iterator that merges elements of the contained iterators.

[`IntoIterator`] enabled version of [`Itertools::kmerge_by`](crate::Itertools::kmerge_by).

```rust
fn kmerge_by<I, F>(iterable: I, less_than: F) -> KMergeBy<<<I as >::Item as IntoIterator>::IntoIter, F>
```



