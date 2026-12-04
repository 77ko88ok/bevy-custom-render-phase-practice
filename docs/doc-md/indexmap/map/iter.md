**indexmap > map > iter**

# Module: map::iter

## Contents

**Structs**

- [`Drain`](#drain) - A draining iterator over the entries of an [`IndexMap`].
- [`ExtractIf`](#extractif) - An extracting iterator for `IndexMap`.
- [`IntoIter`](#intoiter) - An owning iterator over the entries of an [`IndexMap`].
- [`IntoKeys`](#intokeys) - An owning iterator over the keys of an [`IndexMap`].
- [`IntoValues`](#intovalues) - An owning iterator over the values of an [`IndexMap`].
- [`Iter`](#iter) - An iterator over the entries of an [`IndexMap`].
- [`IterMut`](#itermut) - A mutable iterator over the entries of an [`IndexMap`].
- [`IterMut2`](#itermut2) - A mutable iterator over the entries of an [`IndexMap`].
- [`Keys`](#keys) - An iterator over the keys of an [`IndexMap`].
- [`Splice`](#splice) - A splicing iterator for `IndexMap`.
- [`Values`](#values) - An iterator over the values of an [`IndexMap`].
- [`ValuesMut`](#valuesmut) - A mutable iterator over the values of an [`IndexMap`].

---

## indexmap::map::iter::Drain

*Struct*

A draining iterator over the entries of an [`IndexMap`].

This `struct` is created by the [`IndexMap::drain`] method.
See its documentation for more.

**Generic Parameters:**
- 'a
- K
- V

**Methods:**

- `fn as_slice(self: &Self) -> &Slice<K, V>` - Returns a slice of the remaining entries in the iterator.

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



## indexmap::map::iter::ExtractIf

*Struct*

An extracting iterator for `IndexMap`.

This `struct` is created by [`IndexMap::extract_if()`].
See its documentation for more.

**Generic Parameters:**
- 'a
- K
- V
- F

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## indexmap::map::iter::IntoIter

*Struct*

An owning iterator over the entries of an [`IndexMap`].

This `struct` is created by the [`IndexMap::into_iter`] method
(provided by the [`IntoIterator`] trait). See its documentation for more.

**Generic Parameters:**
- K
- V

**Methods:**

- `fn as_slice(self: &Self) -> &Slice<K, V>` - Returns a slice of the remaining entries in the iterator.
- `fn as_mut_slice(self: & mut Self) -> & mut Slice<K, V>` - Returns a mutable slice of the remaining entries in the iterator.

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



## indexmap::map::iter::IntoKeys

*Struct*

An owning iterator over the keys of an [`IndexMap`].

This `struct` is created by the [`IndexMap::into_keys`] method.
See its documentation for more.

**Generic Parameters:**
- K
- V

**Traits:** FusedIterator

**Trait Implementations:**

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
- **Default**
  - `fn default() -> Self`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`



## indexmap::map::iter::IntoValues

*Struct*

An owning iterator over the values of an [`IndexMap`].

This `struct` is created by the [`IndexMap::into_values`] method.
See its documentation for more.

**Generic Parameters:**
- K
- V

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
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn nth_back(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
- **Default**
  - `fn default() -> Self`



## indexmap::map::iter::Iter

*Struct*

An iterator over the entries of an [`IndexMap`].

This `struct` is created by the [`IndexMap::iter`] method.
See its documentation for more.

**Generic Parameters:**
- 'a
- K
- V

**Methods:**

- `fn as_slice(self: &Self) -> &'a Slice<K, V>` - Returns a slice of the remaining entries in the iterator.

**Traits:** FusedIterator

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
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
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`



## indexmap::map::iter::IterMut

*Struct*

A mutable iterator over the entries of an [`IndexMap`].

This `struct` is created by the [`IndexMap::iter_mut`] method.
See its documentation for more.

**Generic Parameters:**
- 'a
- K
- V

**Methods:**

- `fn as_slice(self: &Self) -> &Slice<K, V>` - Returns a slice of the remaining entries in the iterator.
- `fn into_slice(self: Self) -> &'a  mut Slice<K, V>` - Returns a mutable slice of the remaining entries in the iterator.

**Traits:** FusedIterator

**Trait Implementations:**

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
- **Default**
  - `fn default() -> Self`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`



## indexmap::map::iter::IterMut2

*Struct*

A mutable iterator over the entries of an [`IndexMap`].

This `struct` is created by the [`MutableKeys::iter_mut2`][super::MutableKeys::iter_mut2] method.
See its documentation for more.

**Generic Parameters:**
- 'a
- K
- V

**Methods:**

- `fn as_slice(self: &Self) -> &Slice<K, V>` - Returns a slice of the remaining entries in the iterator.
- `fn into_slice(self: Self) -> &'a  mut Slice<K, V>` - Returns a mutable slice of the remaining entries in the iterator.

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
- **Default**
  - `fn default() -> Self`



## indexmap::map::iter::Keys

*Struct*

An iterator over the keys of an [`IndexMap`].

This `struct` is created by the [`IndexMap::keys`] method.
See its documentation for more.

**Generic Parameters:**
- 'a
- K
- V

**Traits:** FusedIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Index**
  - `fn index(self: &Self, index: usize) -> &K` - Returns a reference to the key at the supplied `index`.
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
- **Default**
  - `fn default() -> Self`



## indexmap::map::iter::Splice

*Struct*

A splicing iterator for `IndexMap`.

This `struct` is created by [`IndexMap::splice()`].
See its documentation for more.

**Generic Parameters:**
- 'a
- I
- K
- V
- S

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Drop**
  - `fn drop(self: & mut Self)`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`



## indexmap::map::iter::Values

*Struct*

An iterator over the values of an [`IndexMap`].

This `struct` is created by the [`IndexMap::values`] method.
See its documentation for more.

**Generic Parameters:**
- 'a
- K
- V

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



## indexmap::map::iter::ValuesMut

*Struct*

A mutable iterator over the values of an [`IndexMap`].

This `struct` is created by the [`IndexMap::values_mut`] method.
See its documentation for more.

**Generic Parameters:**
- 'a
- K
- V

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
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn nth_back(self: & mut Self, n: usize) -> Option<<Self as >::Item>`



