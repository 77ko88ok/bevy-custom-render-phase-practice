**weak_table > ptr_weak_hash_set**

# Module: ptr_weak_hash_set

## Contents

**Structs**

- [`Difference`](#difference) - An iterator to return the difference of two sets.
- [`Drain`](#drain) - A draining iterator over the elements of a set.
- [`ExtractIf`](#extractif) - An iterator that removes members that match a given predicate.
- [`Intersection`](#intersection) - An iterator to return the intersection of two sets.
- [`IntoIter`](#intoiter) - An iterator over the elements of a set.
- [`Iter`](#iter) - An iterator over the elements of a set.
- [`SymmetricDifference`](#symmetricdifference) - An iterator to return the symmetric difference of two sets.
- [`Union`](#union) - An iterator to return the union of two sets.

---

## weak_table::ptr_weak_hash_set::Difference

*Struct*

An iterator to return the difference of two sets.

**Generic Parameters:**
- 'a
- T
- S

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## weak_table::ptr_weak_hash_set::Drain

*Struct*

A draining iterator over the elements of a set.

Once this iterator is dropped, all elements are removed from the set,
whether the iterator itself was drained or not.

**Generic Parameters:**
- 'a
- T

**Tuple Struct**: `()`

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## weak_table::ptr_weak_hash_set::ExtractIf

*Struct*

An iterator that removes members that match a given predicate.

**Generic Parameters:**
- 'a
- T
- F

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## weak_table::ptr_weak_hash_set::Intersection

*Struct*

An iterator to return the intersection of two sets.

**Generic Parameters:**
- 'a
- T
- S

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## weak_table::ptr_weak_hash_set::IntoIter

*Struct*

An iterator over the elements of a set.

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## weak_table::ptr_weak_hash_set::Iter

*Struct*

An iterator over the elements of a set.

**Generic Parameters:**
- 'a
- T

**Tuple Struct**: `()`

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## weak_table::ptr_weak_hash_set::SymmetricDifference

*Struct*

An iterator to return the symmetric difference of two sets.

**Generic Parameters:**
- 'a
- T
- S

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## weak_table::ptr_weak_hash_set::Union

*Struct*

An iterator to return the union of two sets.

**Generic Parameters:**
- 'a
- T
- S

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



