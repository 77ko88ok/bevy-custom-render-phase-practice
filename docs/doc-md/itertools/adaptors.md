**itertools > adaptors**

# Module: adaptors

## Contents

**Structs**

- [`Batching`](#batching) - A “meta iterator adaptor”. Its closure receives a reference to the iterator
- [`FilterMapOk`](#filtermapok) - An iterator adapter to filter and apply a transformation on values within a nested `Result::Ok`.
- [`FilterOk`](#filterok) - An iterator adapter to filter values within a nested `Result::Ok`.
- [`Interleave`](#interleave) - An iterator adaptor that alternates elements from two iterators until both
- [`InterleaveShortest`](#interleaveshortest) - An iterator adaptor that alternates elements from the two iterators until
- [`Positions`](#positions) - An iterator adapter to get the positions of each element that matches a predicate.
- [`Product`](#product) - An iterator adaptor that iterates over the cartesian product of
- [`PutBack`](#putback) - An iterator adaptor that allows putting back a single
- [`TakeWhileRef`](#takewhileref) - An iterator adaptor that borrows from a `Clone`-able iterator
- [`Tuple10Combination`](#tuple10combination)
- [`Tuple11Combination`](#tuple11combination)
- [`Tuple12Combination`](#tuple12combination)
- [`Tuple1Combination`](#tuple1combination)
- [`Tuple2Combination`](#tuple2combination)
- [`Tuple3Combination`](#tuple3combination)
- [`Tuple4Combination`](#tuple4combination)
- [`Tuple5Combination`](#tuple5combination)
- [`Tuple6Combination`](#tuple6combination)
- [`Tuple7Combination`](#tuple7combination)
- [`Tuple8Combination`](#tuple8combination)
- [`Tuple9Combination`](#tuple9combination)
- [`TupleCombinations`](#tuplecombinations) - An iterator to iterate through all combinations in a `Clone`-able iterator that produces tuples
- [`Update`](#update) - An iterator adapter to apply a mutating function to each element before yielding it.
- [`WhileSome`](#whilesome) - An iterator adaptor that filters `Option<A>` iterator elements

**Functions**

- [`interleave`](#interleave) - Create an iterator that interleaves elements in `i` and `j`.
- [`put_back`](#put_back) - Create an iterator where you can put back a single item

**Traits**

- [`HasCombination`](#hascombination)

---

## itertools::adaptors::Batching

*Struct*

A “meta iterator adaptor”. Its closure receives a reference to the iterator
and may pick off as many elements as it likes, to produce the next iterator element.

Iterator element type is `X` if the return type of `F` is `Option<X>`.

See [`.batching()`](crate::Itertools::batching) for more information.

**Generic Parameters:**
- I
- F

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut ::std::fmt::Formatter) -> ::std::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## itertools::adaptors::FilterMapOk

*Struct*

An iterator adapter to filter and apply a transformation on values within a nested `Result::Ok`.

See [`.filter_map_ok()`](crate::Itertools::filter_map_ok) for more information.

**Generic Parameters:**
- I
- F

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<Acc, Fold>(self: Self, init: Acc, fold_f: Fold) -> Acc`
  - `fn collect<C>(self: Self) -> C`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn rfold<Acc, Fold>(self: Self, init: Acc, fold_f: Fold) -> Acc`
- **Debug**
  - `fn fmt(self: &Self, f: & mut ::std::fmt::Formatter) -> ::std::fmt::Result`



## itertools::adaptors::FilterOk

*Struct*

An iterator adapter to filter values within a nested `Result::Ok`.

See [`.filter_ok()`](crate::Itertools::filter_ok) for more information.

**Generic Parameters:**
- I
- F

**Traits:** FusedIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut ::std::fmt::Formatter) -> ::std::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<Acc, Fold>(self: Self, init: Acc, fold_f: Fold) -> Acc`
  - `fn collect<C>(self: Self) -> C`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn rfold<Acc, Fold>(self: Self, init: Acc, fold_f: Fold) -> Acc`



## itertools::adaptors::HasCombination

*Trait*

**Methods:**

- `Combination`



## itertools::adaptors::Interleave

*Struct*

An iterator adaptor that alternates elements from two iterators until both
run out.

This iterator is *fused*.

See [`.interleave()`](crate::Itertools::interleave) for more information.

**Generic Parameters:**
- I
- J

**Traits:** FusedIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## itertools::adaptors::InterleaveShortest

*Struct*

An iterator adaptor that alternates elements from the two iterators until
one of them runs out.

This iterator is *fused*.

See [`.interleave_shortest()`](crate::Itertools::interleave_shortest)
for more information.

**Generic Parameters:**
- I
- J

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## itertools::adaptors::Positions

*Struct*

An iterator adapter to get the positions of each element that matches a predicate.

See [`.positions()`](crate::Itertools::positions) for more information.

**Generic Parameters:**
- I
- F

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, G>(self: Self, init: B, func: G) -> B`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn rfold<B, G>(self: Self, init: B, func: G) -> B`
- **Debug**
  - `fn fmt(self: &Self, f: & mut ::std::fmt::Formatter) -> ::std::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## itertools::adaptors::Product

*Struct*

An iterator adaptor that iterates over the cartesian product of
the element sets of two iterators `I` and `J`.

Iterator element type is `(I::Item, J::Item)`.

See [`.cartesian_product()`](crate::Itertools::cartesian_product) for more information.

**Generic Parameters:**
- I
- J

**Traits:** FusedIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<Acc, G>(self: Self, accum: Acc, f: G) -> Acc`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## itertools::adaptors::PutBack

*Struct*

An iterator adaptor that allows putting back a single
item to the front of the iterator.

Iterator element type is `I::Item`.

**Generic Parameters:**
- I

**Methods:**

- `fn with_value(self: Self, value: <I as >::Item) -> Self` - put back value `value` (builder method)
- `fn into_parts(self: Self) -> (Option<<I as >::Item>, I)` - Split the `PutBack` into its parts.
- `fn put_back(self: & mut Self, x: <I as >::Item) -> Option<<I as >::Item>` - Put back a single value to the front of the iterator.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
  - `fn all<G>(self: & mut Self, f: G) -> bool`
  - `fn fold<Acc, G>(self: Self, init: Acc, f: G) -> Acc`
- **PeekingNext**
  - `fn peeking_next<F>(self: & mut Self, accept: F) -> Option<<Self as >::Item>`



## itertools::adaptors::TakeWhileRef

*Struct*

An iterator adaptor that borrows from a `Clone`-able iterator
to only pick off elements while the predicate returns `true`.

See [`.take_while_ref()`](crate::Itertools::take_while_ref) for more information.

**Generic Parameters:**
- 'a
- I
- F

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut ::std::fmt::Formatter) -> ::std::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## itertools::adaptors::Tuple10Combination

*Struct*

**Generic Parameters:**
- I



## itertools::adaptors::Tuple11Combination

*Struct*

**Generic Parameters:**
- I



## itertools::adaptors::Tuple12Combination

*Struct*

**Generic Parameters:**
- I



## itertools::adaptors::Tuple1Combination

*Struct*

**Generic Parameters:**
- I



## itertools::adaptors::Tuple2Combination

*Struct*

**Generic Parameters:**
- I



## itertools::adaptors::Tuple3Combination

*Struct*

**Generic Parameters:**
- I



## itertools::adaptors::Tuple4Combination

*Struct*

**Generic Parameters:**
- I



## itertools::adaptors::Tuple5Combination

*Struct*

**Generic Parameters:**
- I



## itertools::adaptors::Tuple6Combination

*Struct*

**Generic Parameters:**
- I



## itertools::adaptors::Tuple7Combination

*Struct*

**Generic Parameters:**
- I



## itertools::adaptors::Tuple8Combination

*Struct*

**Generic Parameters:**
- I



## itertools::adaptors::Tuple9Combination

*Struct*

**Generic Parameters:**
- I



## itertools::adaptors::TupleCombinations

*Struct*

An iterator to iterate through all combinations in a `Clone`-able iterator that produces tuples
of a specific size.

See [`.tuple_combinations()`](crate::Itertools::tuple_combinations) for more
information.

**Generic Parameters:**
- I
- T

**Traits:** FusedIterator

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`



## itertools::adaptors::Update

*Struct*

An iterator adapter to apply a mutating function to each element before yielding it.

See [`.update()`](crate::Itertools::update) for more information.

**Generic Parameters:**
- I
- F

**Traits:** ExactSizeIterator, FusedIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut ::std::fmt::Formatter) -> ::std::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<Acc, G>(self: Self, init: Acc, g: G) -> Acc`
  - `fn collect<C>(self: Self) -> C`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`



## itertools::adaptors::WhileSome

*Struct*

An iterator adaptor that filters `Option<A>` iterator elements
and produces `A`. Stops on the first `None` encountered.

See [`.while_some()`](crate::Itertools::while_some) for more information.

**Generic Parameters:**
- I

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, acc: B, f: F) -> B`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## itertools::adaptors::interleave

*Function*

Create an iterator that interleaves elements in `i` and `j`.

[`IntoIterator`] enabled version of [`Itertools::interleave`](crate::Itertools::interleave).

```rust
fn interleave<I, J>(i: I, j: J) -> Interleave<<I as IntoIterator>::IntoIter, <J as IntoIterator>::IntoIter>
```



## itertools::adaptors::put_back

*Function*

Create an iterator where you can put back a single item

```rust
fn put_back<I>(iterable: I) -> PutBack<<I as >::IntoIter>
```



