**itertools**

# Module: itertools

## Contents

**Modules**

- [`structs`](#structs) - The concrete iterator types.
- [`traits`](#traits) - Traits helpful for using certain `Itertools` methods in generic contexts.

**Macros**

- [`chain`](#chain) - [Chain][`chain`] zero or more iterators together into one sequence.
- [`iproduct`](#iproduct) - Create an iterator over the “cartesian product” of iterators.
- [`izip`](#izip) - Create an iterator running multiple iterators in lockstep.

**Enums**

- [`FoldWhile`](#foldwhile) - An enum used for controlling the execution of `fold_while`.

**Functions**

- [`assert_equal`](#assert_equal) - Assert that two iterables produce equal sequences, with the same
- [`equal`](#equal) - Return `true` if both iterables produce equal sequences
- [`partition`](#partition) - Partition a sequence using predicate `pred` so that elements

**Traits**

- [`Itertools`](#itertools) - An [`Iterator`] blanket implementation that provides extra adaptors and

---

## itertools::FoldWhile

*Enum*

An enum used for controlling the execution of `fold_while`.

See [`.fold_while()`](Itertools::fold_while) for more information.

**Generic Parameters:**
- T

**Variants:**
- `Continue(T)` - Continue folding with this value
- `Done(T)` - Fold is complete and will return this value

**Methods:**

- `fn into_inner(self: Self) -> T` - Return the value in the continue or done.
- `fn is_done(self: &Self) -> bool` - Return true if `self` is `Done`, false if it is `Continue`.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## itertools::Itertools

*Trait*

An [`Iterator`] blanket implementation that provides extra adaptors and
methods.

This trait defines a number of methods. They are divided into two groups:

* *Adaptors* take an iterator and parameter as input, and return
  a new iterator value. These are listed first in the trait. An example
  of an adaptor is [`.interleave()`](Itertools::interleave)

* *Regular methods* are those that don't return iterators and instead
  return a regular value of some other kind.
  [`.next_tuple()`](Itertools::next_tuple) is an example and the first regular
  method in the list.

**Methods:**

- `interleave`: Alternate elements from two iterators until both have run out.
- `interleave_shortest`: Alternate elements from two iterators until at least one of them has run
- `intersperse`: An iterator adaptor to insert a particular value
- `intersperse_with`: An iterator adaptor to insert a particular value created by a function
- `get`: Returns an iterator over a subsection of the iterator.
- `zip_longest`: Create an iterator which iterates over both this and the specified
- `zip_eq`: Create an iterator which iterates over both this and the specified
- `batching`: A “meta iterator adaptor”. Its closure receives a reference to the
- `chunk_by`: Return an *iterable* that can group iterator elements.
- `group_by`: See [`.chunk_by()`](Itertools::chunk_by).
- `chunks`: Return an *iterable* that can chunk the iterator.
- `tuple_windows`: Return an iterator over all contiguous windows producing tuples of
- `circular_tuple_windows`: Return an iterator over all windows, wrapping back to the first
- `tuples`: Return an iterator that groups the items in tuples of a specific size
- `tee`: Split into an iterator pair that both yield all elements from
- `map_into`: Convert each item of the iterator using the [`Into`] trait.
- `map_ok`: Return an iterator adaptor that applies the provided closure
- `filter_ok`: Return an iterator adaptor that filters every `Result::Ok`
- `filter_map_ok`: Return an iterator adaptor that filters and transforms every
- `flatten_ok`: Return an iterator adaptor that flattens every `Result::Ok` value into
- `process_results`: “Lift” a function of the values of the current iterator so as to process
- `merge`: Return an iterator adaptor that merges the two base iterators in
- `merge_by`: Return an iterator adaptor that merges the two base iterators in order.
- `merge_join_by`: Create an iterator that merges items from both this and the specified
- `kmerge`: Return an iterator adaptor that flattens an iterator of iterators by
- `kmerge_by`: Return an iterator adaptor that flattens an iterator of iterators by
- `cartesian_product`: Return an iterator adaptor that iterates over the cartesian product of
- `multi_cartesian_product`: Return an iterator adaptor that iterates over the cartesian product of
- `coalesce`: Return an iterator adaptor that uses the passed-in closure to
- `dedup`: Remove duplicates from sections of consecutive identical elements.
- `dedup_by`: Remove duplicates from sections of consecutive identical elements,
- `dedup_with_count`: Remove duplicates from sections of consecutive identical elements, while keeping a count of
- `dedup_by_with_count`: Remove duplicates from sections of consecutive identical elements, while keeping a count of
- `duplicates`: Return an iterator adaptor that produces elements that appear more than once during the
- `duplicates_by`: Return an iterator adaptor that produces elements that appear more than once during the
- `unique`: Return an iterator adaptor that filters out elements that have
- `unique_by`: Return an iterator adaptor that filters out elements that have
- `peeking_take_while`: Return an iterator adaptor that borrows from this iterator and
- `take_while_ref`: Return an iterator adaptor that borrows from a `Clone`-able iterator
- `take_while_inclusive`: Returns an iterator adaptor that consumes elements while the given
- `while_some`: Return an iterator adaptor that filters `Option<A>` iterator elements
- `tuple_combinations`: Return an iterator adaptor that iterates over the combinations of the
- `array_combinations`: Return an iterator adaptor that iterates over the combinations of the
- `combinations`: Return an iterator adaptor that iterates over the `k`-length combinations of
- `combinations_with_replacement`: Return an iterator that iterates over the `k`-length combinations of
- `permutations`: Return an iterator adaptor that iterates over all k-permutations of the
- `powerset`: Return an iterator that iterates through the powerset of the elements from an
- `pad_using`: Return an iterator adaptor that pads the sequence to a minimum length of
- `with_position`: Return an iterator adaptor that combines each element with a `Position` to
- `positions`: Return an iterator adaptor that yields the indices of all elements
- `update`: Return an iterator adaptor that applies a mutating function
- `next_array`: Advances the iterator and returns the next items grouped in an array of
- `collect_array`: Collects all items from the iterator into an array of a specific size.
- `next_tuple`: Advances the iterator and returns the next items grouped in a tuple of
- `collect_tuple`: Collects all items from the iterator into a tuple of a specific size
- `find_position`: Find the position and value of the first element satisfying a predicate.
- `find_or_last`: Find the value of the first element satisfying a predicate or return the last element, if any.
- `find_or_first`: Find the value of the first element satisfying a predicate or return the first element, if any.
- `contains`: Returns `true` if the given item is present in this iterator.
- `all_equal`: Check whether all elements compare equal.
- `all_equal_value`: If there are elements and they are all equal, return a single copy of that element.
- `all_unique`: Check whether all elements are unique (non equal).
- `dropping`: Consume the first `n` elements from the iterator eagerly,
- `dropping_back`: Consume the last `n` elements from the iterator eagerly,
- `concat`: Combine all an iterator's elements into one element by using [`Extend`].
- `collect_vec`: `.collect_vec()` is simply a type specialization of [`Iterator::collect`],
- `try_collect`: `.try_collect()` is more convenient way of writing
- `set_from`: Assign to each reference in `self` from the `from` iterator,
- `join`: Combine all iterator elements into one `String`, separated by `sep`.
- `format`: Format all iterator elements, separated by `sep`.
- `format_with`: Format all iterator elements, separated by `sep`.
- `fold_ok`: Fold `Result` values from an iterator.
- `fold_options`: Fold `Option` values from an iterator.
- `fold1`: Accumulator of the elements in the iterator.
- `tree_reduce`: Accumulate the elements in the iterator in a tree-like manner.
- `tree_fold1`: See [`.tree_reduce()`](Itertools::tree_reduce).
- `fold_while`: An iterator method that applies a function, producing a single, final value.
- `sum1`: Iterate over the entire iterator and add all the elements.
- `product1`: Iterate over the entire iterator and multiply all the elements.
- `sorted_unstable`: Sort all iterator elements into a new iterator in ascending order.
- `sorted_unstable_by`: Sort all iterator elements into a new iterator in ascending order.
- `sorted_unstable_by_key`: Sort all iterator elements into a new iterator in ascending order.
- `sorted`: Sort all iterator elements into a new iterator in ascending order.
- `sorted_by`: Sort all iterator elements into a new iterator in ascending order.
- `sorted_by_key`: Sort all iterator elements into a new iterator in ascending order.
- `sorted_by_cached_key`: Sort all iterator elements into a new iterator in ascending order. The key function is
- `k_smallest`: Sort the k smallest elements into a new iterator, in ascending order.
- `k_smallest_by`: Sort the k smallest elements into a new iterator using the provided comparison.
- `k_smallest_by_key`: Return the elements producing the k smallest outputs of the provided function.
- `k_smallest_relaxed`: Sort the k smallest elements into a new iterator, in ascending order, relaxing the amount of memory required.
- `k_smallest_relaxed_by`: Sort the k smallest elements into a new iterator using the provided comparison, relaxing the amount of memory required.
- `k_smallest_relaxed_by_key`: Return the elements producing the k smallest outputs of the provided function, relaxing the amount of memory required.
- `k_largest`: Sort the k largest elements into a new iterator, in descending order.
- `k_largest_by`: Sort the k largest elements into a new iterator using the provided comparison.
- `k_largest_by_key`: Return the elements producing the k largest outputs of the provided function.
- `k_largest_relaxed`: Sort the k largest elements into a new iterator, in descending order, relaxing the amount of memory required.
- `k_largest_relaxed_by`: Sort the k largest elements into a new iterator using the provided comparison, relaxing the amount of memory required.
- `k_largest_relaxed_by_key`: Return the elements producing the k largest outputs of the provided function, relaxing the amount of memory required.
- `tail`: Consumes the iterator and return an iterator of the last `n` elements.
- `partition_map`: Collect all iterator elements into one of two
- `partition_result`: Partition a sequence of `Result`s into one list of all the `Ok` elements
- `into_group_map`: Return a `HashMap` of keys mapped to `Vec`s of values. Keys and values
- `into_group_map_by`: Return a `HashMap` of keys mapped to `Vec`s of values. The key is specified
- `into_grouping_map`: Constructs a `GroupingMap` to be used later with one of the efficient
- `into_grouping_map_by`: Constructs a `GroupingMap` to be used later with one of the efficient
- `min_set`: Return all minimum elements of an iterator.
- `min_set_by`: Return all minimum elements of an iterator, as determined by
- `min_set_by_key`: Return all minimum elements of an iterator, as determined by
- `max_set`: Return all maximum elements of an iterator.
- `max_set_by`: Return all maximum elements of an iterator, as determined by
- `max_set_by_key`: Return all maximum elements of an iterator, as determined by
- `minmax`: Return the minimum and maximum elements in the iterator.
- `minmax_by_key`: Return the minimum and maximum element of an iterator, as determined by
- `minmax_by`: Return the minimum and maximum element of an iterator, as determined by
- `position_max`: Return the position of the maximum element in the iterator.
- `position_max_by_key`: Return the position of the maximum element in the iterator, as
- `position_max_by`: Return the position of the maximum element in the iterator, as
- `position_min`: Return the position of the minimum element in the iterator.
- `position_min_by_key`: Return the position of the minimum element in the iterator, as
- `position_min_by`: Return the position of the minimum element in the iterator, as
- `position_minmax`: Return the positions of the minimum and maximum elements in
- `position_minmax_by_key`: Return the postions of the minimum and maximum elements of an
- `position_minmax_by`: Return the postions of the minimum and maximum elements of an
- `exactly_one`: If the iterator yields exactly one element, that element will be returned, otherwise
- `at_most_one`: If the iterator yields no elements, `Ok(None)` will be returned. If the iterator yields
- `multipeek`: An iterator adaptor that allows the user to peek at multiple `.next()`
- `counts`: Collect the items in this iterator and return a `HashMap` which
- `counts_by`: Collect the items in this iterator and return a `HashMap` which
- `multiunzip`: Converts an iterator of tuples into a tuple of containers.
- `try_len`: Returns the length of the iterator if one exists.



## itertools::assert_equal

*Function*

Assert that two iterables produce equal sequences, with the same
semantics as [`equal(a, b)`](equal).

**Panics** on assertion failure with a message that shows the
two different elements and the iteration index.

```should_panic
# use itertools::assert_equal;
assert_equal("exceed".split('c'), "excess".split('c'));
// ^PANIC: panicked at 'Failed assertion Some("eed") == Some("ess") for iteration 1'.
```

```rust
fn assert_equal<I, J>(a: I, b: J)
```



## itertools::chain

*Declarative Macro*

[Chain][`chain`] zero or more iterators together into one sequence.

The comma-separated arguments must implement [`IntoIterator`].
The final argument may be followed by a trailing comma.

[`chain`]: Iterator::chain

# Examples

Empty invocations of `chain!` expand to an invocation of [`std::iter::empty`]:
```
use std::iter;
use itertools::chain;

let _: iter::Empty<()> = chain!();
let _: iter::Empty<i8> = chain!();
```

Invocations of `chain!` with one argument expand to [`arg.into_iter()`](IntoIterator):
```
use std::ops::Range;
use itertools::chain;
let _: <Range<_> as IntoIterator>::IntoIter = chain!(2..6,); // trailing comma optional!
let _:     <&[_] as IntoIterator>::IntoIter = chain!(&[2, 3, 4]);
```

Invocations of `chain!` with multiple arguments [`.into_iter()`](IntoIterator) each
argument, and then [`chain`] them together:
```
use std::{iter::*, slice};
use itertools::{assert_equal, chain};

// e.g., this:
let with_macro:  Chain<Chain<Once<_>, Take<Repeat<_>>>, slice::Iter<_>> =
    chain![once(&0), repeat(&1).take(2), &[2, 3, 5],];

// ...is equivalent to this:
let with_method: Chain<Chain<Once<_>, Take<Repeat<_>>>, slice::Iter<_>> =
    once(&0)
        .chain(repeat(&1).take(2))
        .chain(&[2, 3, 5]);

assert_equal(with_macro, with_method);
```

```rust
macro_rules! chain {
    () => { ... };
    ($first:expr $(, $rest:expr )* $(,)?) => { ... };
}
```



## itertools::equal

*Function*

Return `true` if both iterables produce equal sequences
(elements pairwise equal and sequences of the same length),
`false` otherwise.

[`IntoIterator`] enabled version of [`Iterator::eq`].

```
assert!(itertools::equal(vec![1, 2, 3], 1..4));
assert!(!itertools::equal(&[0, 0], &[0, 0, 0]));
```

```rust
fn equal<I, J>(a: I, b: J) -> bool
```



## itertools::iproduct

*Declarative Macro*

Create an iterator over the “cartesian product” of iterators.

Iterator element type is like `(A, B, ..., E)` if formed
from iterators `(I, J, ..., M)` with element types `I::Item = A`, `J::Item = B`, etc.

```
# use itertools::iproduct;
#
# fn main() {
// Iterate over the coordinates of a 4 x 4 x 4 grid
// from (0, 0, 0), (0, 0, 1), .., (0, 1, 0), (0, 1, 1), .. etc until (3, 3, 3)
for (i, j, k) in iproduct!(0..4, 0..4, 0..4) {
   // ..
   # let _ = (i, j, k);
}
# }
```

```rust
macro_rules! iproduct {
    (@flatten $I:expr,) => { ... };
    (@flatten $I:expr, $J:expr, $($K:expr,)*) => { ... };
    () => { ... };
    ($I:expr $(,)?) => { ... };
    ($I:expr, $J:expr $(,)?) => { ... };
    ($I:expr, $J:expr, $($K:expr),+ $(,)?) => { ... };
}
```



## itertools::izip

*Declarative Macro*

Create an iterator running multiple iterators in lockstep.

The `izip!` iterator yields elements until any subiterator
returns `None`.

This is a version of the standard ``.zip()`` that's supporting more than
two iterators. The iterator element type is a tuple with one element
from each of the input iterators. Just like ``.zip()``, the iteration stops
when the shortest of the inputs reaches its end.

**Note:** The result of this macro is in the general case an iterator
composed of repeated `.zip()` and a `.map()`; it has an anonymous type.
The special cases of one and two arguments produce the equivalent of
`$a.into_iter()` and `$a.into_iter().zip($b)` respectively.

Prefer this macro `izip!()` over [`multizip`] for the performance benefits
of using the standard library `.zip()`.

```
# use itertools::izip;
#
# fn main() {

// iterate over three sequences side-by-side
let mut results = [0, 0, 0, 0];
let inputs = [3, 7, 9, 6];

for (r, index, input) in izip!(&mut results, 0..10, &inputs) {
    *r = index * 10 + input;
}

assert_eq!(results, [0 + 3, 10 + 7, 29, 36]);
# }
```

```rust
macro_rules! izip {
    ( @closure $p:pat => $tup:expr ) => { ... };
    ( @closure $p:pat => ( $($tup:tt)* ) , $_iter:expr $( , $tail:expr )* ) => { ... };
    ($first:expr $(,)*) => { ... };
    ($first:expr, $second:expr $(,)*) => { ... };
    ( $first:expr $( , $rest:expr )* $(,)* ) => { ... };
}
```



## itertools::partition

*Function*

Partition a sequence using predicate `pred` so that elements
that map to `true` are placed before elements which map to `false`.

The order within the partitions is arbitrary.

Return the index of the split point.

```
use itertools::partition;

# // use repeated numbers to not promise any ordering
let mut data = [7, 1, 1, 7, 1, 1, 7];
let split_index = partition(&mut data, |elt| *elt >= 3);

assert_eq!(data, [7, 7, 7, 1, 1, 1, 1]);
assert_eq!(split_index, 3);
```

```rust
fn partition<'a, A, I, F>(iter: I, pred: F) -> usize
```



## Module: structs

The concrete iterator types.



## Module: traits

Traits helpful for using certain `Itertools` methods in generic contexts.



