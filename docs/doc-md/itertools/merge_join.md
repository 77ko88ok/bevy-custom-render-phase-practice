**itertools > merge_join**

# Module: merge_join

## Contents

**Structs**

- [`MergeBy`](#mergeby) - An iterator adaptor that merges the two base iterators in ascending order.
- [`MergeFuncLR`](#mergefunclr)
- [`MergeLte`](#mergelte)

**Functions**

- [`merge`](#merge) - Create an iterator that merges elements in `i` and `j`.
- [`merge_join_by`](#merge_join_by) - Return an iterator adaptor that merge-joins items from the two base iterators in ascending order.

**Traits**

- [`FuncLR`](#funclr)
- [`OrderingOrBool`](#orderingorbool)

**Type Aliases**

- [`Merge`](#merge) - An iterator adaptor that merges the two base iterators in ascending order.
- [`MergeJoinBy`](#mergejoinby) - An iterator adaptor that merge-joins items from the two base iterators in ascending order.

---

## itertools::merge_join::FuncLR

*Trait*

**Methods:**

- `T`



## itertools::merge_join::Merge

*Type Alias*: `MergeBy<I, J, MergeLte>`

An iterator adaptor that merges the two base iterators in ascending order.
If both base iterators are sorted (ascending), the result is sorted.

Iterator element type is `I::Item`.

See [`.merge()`](crate::Itertools::merge_by) for more information.



## itertools::merge_join::MergeBy

*Struct*

An iterator adaptor that merges the two base iterators in ascending order.
If both base iterators are sorted (ascending), the result is sorted.

Iterator element type is `I::Item`.

See [`.merge_by()`](crate::Itertools::merge_by) for more information.

**Generic Parameters:**
- I
- J
- F

**Traits:** FusedIterator

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn fold<B, G>(self: Self, init: B, f: G) -> B`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut ::std::fmt::Formatter) -> ::std::fmt::Result`



## itertools::merge_join::MergeFuncLR

*Struct*

**Generic Parameters:**
- F
- T

**Tuple Struct**: `()`



## itertools::merge_join::MergeJoinBy

*Type Alias*: `MergeBy<I, J, MergeFuncLR<F, <F as FuncLR>::T>>`

An iterator adaptor that merge-joins items from the two base iterators in ascending order.

See [`.merge_join_by()`](crate::Itertools::merge_join_by) for more information.



## itertools::merge_join::MergeLte

*Struct*

**Unit Struct**



## itertools::merge_join::OrderingOrBool

*Trait*

**Methods:**

- `MergeResult`
- `left`
- `right`
- `merge`
- `size_hint`



## itertools::merge_join::merge

*Function*

Create an iterator that merges elements in `i` and `j`.

[`IntoIterator`] enabled version of [`Itertools::merge`](crate::Itertools::merge).

```
use itertools::merge;

for elt in merge(&[1, 2, 3], &[2, 3, 4]) {
    /* loop body */
    # let _ = elt;
}
```

```rust
fn merge<I, J>(i: I, j: J) -> Merge<<I as IntoIterator>::IntoIter, <J as IntoIterator>::IntoIter>
```



## itertools::merge_join::merge_join_by

*Function*

Return an iterator adaptor that merge-joins items from the two base iterators in ascending order.

[`IntoIterator`] enabled version of [`Itertools::merge_join_by`].

```rust
fn merge_join_by<I, J, F, T>(left: I, right: J, cmp_fn: F) -> MergeJoinBy<<I as >::IntoIter, <J as >::IntoIter, F>
```



