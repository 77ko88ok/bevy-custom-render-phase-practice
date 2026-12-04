**indexmap > set > iter**

# Module: set::iter

## Contents

**Structs**

- [`Difference`](#difference) - A lazy iterator producing elements in the difference of [`IndexSet`]s.
- [`Drain`](#drain) - A draining iterator over the items of an [`IndexSet`].
- [`ExtractIf`](#extractif) - An extracting iterator for `IndexSet`.
- [`Intersection`](#intersection) - A lazy iterator producing elements in the intersection of [`IndexSet`]s.
- [`IntoIter`](#intoiter) - An owning iterator over the items of an [`IndexSet`].
- [`Iter`](#iter) - An iterator over the items of an [`IndexSet`].
- [`Splice`](#splice) - A splicing iterator for `IndexSet`.
- [`SymmetricDifference`](#symmetricdifference) - A lazy iterator producing elements in the symmetric difference of [`IndexSet`]s.
- [`Union`](#union) - A lazy iterator producing elements in the union of [`IndexSet`]s.

---

## indexmap::set::iter::Difference

*Struct*

A lazy iterator producing elements in the difference of [`IndexSet`]s.

This `struct` is created by the [`IndexSet::difference`] method.
See its documentation for more.

**Generic Parameters:**
- 'a
- T
- S

**Traits:** FusedIterator

**Trait Implementations:**

- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## indexmap::set::iter::Drain

*Struct*

A draining iterator over the items of an [`IndexSet`].

This `struct` is created by the [`IndexSet::drain`] method.
See its documentation for more.

**Generic Parameters:**
- 'a
- T

**Methods:**

- `fn as_slice(self: &Self) -> &Slice<T>` - Returns a slice of the remaining entries in the iterator.

**Traits:** FusedIterator

**Trait Implementations:**

- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
  - `fn collect<C>(self: Self) -> C`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn nth_back(self: & mut Self, n: usize) -> Option<<Self as >::Item>`



## indexmap::set::iter::ExtractIf

*Struct*

An extracting iterator for `IndexSet`.

This `struct` is created by [`IndexSet::extract_if()`].
See its documentation for more.

**Generic Parameters:**
- 'a
- T
- F

**Traits:** FusedIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## indexmap::set::iter::Intersection

*Struct*

A lazy iterator producing elements in the intersection of [`IndexSet`]s.

This `struct` is created by the [`IndexSet::intersection`] method.
See its documentation for more.

**Generic Parameters:**
- 'a
- T
- S

**Traits:** FusedIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## indexmap::set::iter::IntoIter

*Struct*

An owning iterator over the items of an [`IndexSet`].

This `struct` is created by the [`IndexSet::into_iter`] method
(provided by the [`IntoIterator`] trait). See its documentation for more.

**Generic Parameters:**
- T

**Methods:**

- `fn as_slice(self: &Self) -> &Slice<T>` - Returns a slice of the remaining entries in the iterator.

**Traits:** FusedIterator

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
  - `fn collect<C>(self: Self) -> C`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn nth_back(self: & mut Self, n: usize) -> Option<<Self as >::Item>`



## indexmap::set::iter::Iter

*Struct*

An iterator over the items of an [`IndexSet`].

This `struct` is created by the [`IndexSet::iter`] method.
See its documentation for more.

**Generic Parameters:**
- 'a
- T

**Methods:**

- `fn as_slice(self: &Self) -> &'a Slice<T>` - Returns a slice of the remaining entries in the iterator.

**Traits:** FusedIterator

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
  - `fn collect<C>(self: Self) -> C`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn nth_back(self: & mut Self, n: usize) -> Option<<Self as >::Item>`



## indexmap::set::iter::Splice

*Struct*

A splicing iterator for `IndexSet`.

This `struct` is created by [`IndexSet::splice()`].
See its documentation for more.

**Generic Parameters:**
- 'a
- I
- T
- S

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`



## indexmap::set::iter::SymmetricDifference

*Struct*

A lazy iterator producing elements in the symmetric difference of [`IndexSet`]s.

This `struct` is created by the [`IndexSet::symmetric_difference`] method.
See its documentation for more.

**Generic Parameters:**
- 'a
- T
- S1
- S2

**Traits:** FusedIterator

**Trait Implementations:**

- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn rfold<B, F>(self: Self, init: B, f: F) -> B`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`



## indexmap::set::iter::Union

*Struct*

A lazy iterator producing elements in the union of [`IndexSet`]s.

This `struct` is created by the [`IndexSet::union`] method.
See its documentation for more.

**Generic Parameters:**
- 'a
- T
- S

**Traits:** FusedIterator

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn rfold<B, F>(self: Self, init: B, f: F) -> B`



