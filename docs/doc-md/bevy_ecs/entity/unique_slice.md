**bevy_ecs > entity > unique_slice**

# Module: entity::unique_slice

## Contents

**Structs**

- [`UniqueEntityEquivalentSlice`](#uniqueentityequivalentslice) - A slice that contains only unique entities.
- [`UniqueEntityEquivalentSliceIter`](#uniqueentityequivalentsliceiter) - An iterator that yields `&UniqueEntityEquivalentSlice`. Note that an entity may appear
- [`UniqueEntityEquivalentSliceIterMut`](#uniqueentityequivalentsliceitermut) - An iterator that yields `&mut UniqueEntityEquivalentSlice`. Note that an entity may appear

**Functions**

- [`cast_slice_of_mut_unique_entity_slice_mut`](#cast_slice_of_mut_unique_entity_slice_mut) - Casts a mutable slice of mutable entity slices to a slice of mutable [`UniqueEntityEquivalentSlice`]s.
- [`cast_slice_of_unique_entity_slice`](#cast_slice_of_unique_entity_slice) - Casts a slice of entity slices to a slice of [`UniqueEntityEquivalentSlice`]s.
- [`cast_slice_of_unique_entity_slice_mut`](#cast_slice_of_unique_entity_slice_mut) - Casts a mutable slice of entity slices to a slice of [`UniqueEntityEquivalentSlice`]s.
- [`from_mut`](#from_mut) - Converts a reference to T into a slice of length 1 (without copying).
- [`from_raw_parts`](#from_raw_parts) - Forms a slice from a pointer and a length.
- [`from_raw_parts_mut`](#from_raw_parts_mut) - Performs the same functionality as [`from_raw_parts`], except that a mutable slice is returned.
- [`from_ref`](#from_ref) - Converts a reference to T into a slice of length 1 (without copying).

**Type Aliases**

- [`ChunkBy`](#chunkby) - An iterator over slice in (non-overlapping) chunks separated by a predicate.
- [`ChunkByMut`](#chunkbymut) - An iterator over slice in (non-overlapping) mutable chunks separated
- [`Chunks`](#chunks) - An iterator over a slice in (non-overlapping) chunks (`chunk_size` elements at a
- [`ChunksExact`](#chunksexact) - An iterator over a slice in (non-overlapping) chunks (`chunk_size` elements at a
- [`ChunksExactMut`](#chunksexactmut) - An iterator over a slice in (non-overlapping) mutable chunks (`chunk_size`
- [`ChunksMut`](#chunksmut) - An iterator over a slice in (non-overlapping) mutable chunks (`chunk_size`
- [`Iter`](#iter) - Immutable slice iterator.
- [`IterMut`](#itermut) - Mutable slice iterator.
- [`RChunks`](#rchunks) - An iterator over a slice in (non-overlapping) chunks (`chunk_size` elements at a
- [`RChunksExact`](#rchunksexact) - An iterator over a slice in (non-overlapping) chunks (`chunk_size` elements at a
- [`RChunksExactMut`](#rchunksexactmut) - An iterator over a slice in (non-overlapping) mutable chunks (`chunk_size`
- [`RChunksMut`](#rchunksmut) - An iterator over a slice in (non-overlapping) mutable chunks (`chunk_size`
- [`RSplit`](#rsplit) - An iterator over subslices separated by elements that match a predicate
- [`RSplitMut`](#rsplitmut) - An iterator over the subslices of the vector which are separated
- [`RSplitN`](#rsplitn) - An iterator over subslices separated by elements that match a
- [`RSplitNMut`](#rsplitnmut) - An iterator over subslices separated by elements that match a
- [`Split`](#split) - An iterator over subslices separated by elements that match a predicate
- [`SplitInclusive`](#splitinclusive) - An iterator over subslices separated by elements that match a predicate
- [`SplitInclusiveMut`](#splitinclusivemut) - An iterator over the mutable subslices of the vector which are separated
- [`SplitMut`](#splitmut) - An iterator over the mutable subslices of the vector which are separated
- [`SplitN`](#splitn) - An iterator over subslices separated by elements that match a predicate
- [`SplitNMut`](#splitnmut) - An iterator over subslices separated by elements that match a predicate
- [`UniqueEntitySlice`](#uniqueentityslice) - A slice that contains only unique [`Entity`].
- [`Windows`](#windows) - An iterator over overlapping subslices of length `size`.

---

## bevy_ecs::entity::unique_slice::ChunkBy

*Type Alias*: `UniqueEntityEquivalentSliceIter<'a, T, slice::ChunkBy<'a, T, P>>`

An iterator over slice in (non-overlapping) chunks separated by a predicate.

This struct is created by [`UniqueEntityEquivalentSlice::chunk_by`].



## bevy_ecs::entity::unique_slice::ChunkByMut

*Type Alias*: `UniqueEntityEquivalentSliceIterMut<'a, T, slice::ChunkByMut<'a, T, P>>`

An iterator over slice in (non-overlapping) mutable chunks separated
by a predicate.

This struct is created by [`UniqueEntityEquivalentSlice::chunk_by_mut`].



## bevy_ecs::entity::unique_slice::Chunks

*Type Alias*: `UniqueEntityEquivalentSliceIter<'a, T, slice::Chunks<'a, T>>`

An iterator over a slice in (non-overlapping) chunks (`chunk_size` elements at a
time), starting at the beginning of the slice.

This struct is created by [`UniqueEntityEquivalentSlice::chunks`].



## bevy_ecs::entity::unique_slice::ChunksExact

*Type Alias*: `UniqueEntityEquivalentSliceIter<'a, T, slice::ChunksExact<'a, T>>`

An iterator over a slice in (non-overlapping) chunks (`chunk_size` elements at a
time), starting at the beginning of the slice.

This struct is created by [`UniqueEntityEquivalentSlice::chunks_exact`].



## bevy_ecs::entity::unique_slice::ChunksExactMut

*Type Alias*: `UniqueEntityEquivalentSliceIterMut<'a, T, slice::ChunksExactMut<'a, T>>`

An iterator over a slice in (non-overlapping) mutable chunks (`chunk_size`
elements at a time), starting at the beginning of the slice.

This struct is created by [`UniqueEntityEquivalentSlice::chunks_exact_mut`].



## bevy_ecs::entity::unique_slice::ChunksMut

*Type Alias*: `UniqueEntityEquivalentSliceIterMut<'a, T, slice::ChunksMut<'a, T>>`

An iterator over a slice in (non-overlapping) mutable chunks (`chunk_size`
elements at a time), starting at the beginning of the slice.

This struct is created by [`UniqueEntityEquivalentSlice::chunks_mut`].



## bevy_ecs::entity::unique_slice::Iter

*Type Alias*: `super::UniqueEntityIter<slice::Iter<'a, T>>`

Immutable slice iterator.

This struct is created by [`iter`] method on [`UniqueEntityEquivalentSlice`] and
the [`IntoIterator`] impls on it and [`UniqueEntityEquivalentVec`].

[`iter`]: `UniqueEntityEquivalentSlice::iter`



## bevy_ecs::entity::unique_slice::IterMut

*Type Alias*: `super::UniqueEntityIter<slice::IterMut<'a, T>>`

Mutable slice iterator.



## bevy_ecs::entity::unique_slice::RChunks

*Type Alias*: `UniqueEntityEquivalentSliceIter<'a, T, slice::RChunks<'a, T>>`

An iterator over a slice in (non-overlapping) chunks (`chunk_size` elements at a
time), starting at the end of the slice.

This struct is created by [`UniqueEntityEquivalentSlice::rchunks`].



## bevy_ecs::entity::unique_slice::RChunksExact

*Type Alias*: `UniqueEntityEquivalentSliceIter<'a, T, slice::RChunksExact<'a, T>>`

An iterator over a slice in (non-overlapping) chunks (`chunk_size` elements at a
time), starting at the end of the slice.

This struct is created by [`UniqueEntityEquivalentSlice::rchunks_exact`].



## bevy_ecs::entity::unique_slice::RChunksExactMut

*Type Alias*: `UniqueEntityEquivalentSliceIterMut<'a, T, slice::RChunksExactMut<'a, T>>`

An iterator over a slice in (non-overlapping) mutable chunks (`chunk_size`
elements at a time), starting at the end of the slice.

This struct is created by [`UniqueEntityEquivalentSlice::rchunks_exact_mut`].



## bevy_ecs::entity::unique_slice::RChunksMut

*Type Alias*: `UniqueEntityEquivalentSliceIterMut<'a, T, slice::RChunksMut<'a, T>>`

An iterator over a slice in (non-overlapping) mutable chunks (`chunk_size`
elements at a time), starting at the end of the slice.

This struct is created by [`UniqueEntityEquivalentSlice::rchunks_mut`].



## bevy_ecs::entity::unique_slice::RSplit

*Type Alias*: `UniqueEntityEquivalentSliceIter<'a, T, slice::RSplit<'a, T, P>>`

An iterator over subslices separated by elements that match a predicate
function, starting from the end of the slice.

This struct is created by [`UniqueEntityEquivalentSlice::rsplit`].



## bevy_ecs::entity::unique_slice::RSplitMut

*Type Alias*: `UniqueEntityEquivalentSliceIterMut<'a, T, slice::RSplitMut<'a, T, P>>`

An iterator over the subslices of the vector which are separated
by elements that match `pred`, starting from the end of the slice.

This struct is created by [`UniqueEntityEquivalentSlice::rsplit_mut`].



## bevy_ecs::entity::unique_slice::RSplitN

*Type Alias*: `UniqueEntityEquivalentSliceIter<'a, T, slice::RSplitN<'a, T, P>>`

An iterator over subslices separated by elements that match a
predicate function, limited to a given number of splits, starting
from the end of the slice.

This struct is created by [`UniqueEntityEquivalentSlice::rsplitn`].



## bevy_ecs::entity::unique_slice::RSplitNMut

*Type Alias*: `UniqueEntityEquivalentSliceIterMut<'a, T, slice::RSplitNMut<'a, T, P>>`

An iterator over subslices separated by elements that match a
predicate function, limited to a given number of splits, starting
from the end of the slice.

This struct is created by [`UniqueEntityEquivalentSlice::rsplitn_mut`].



## bevy_ecs::entity::unique_slice::Split

*Type Alias*: `UniqueEntityEquivalentSliceIter<'a, T, slice::Split<'a, T, P>>`

An iterator over subslices separated by elements that match a predicate
function.

This struct is created by [`UniqueEntityEquivalentSlice::split`].



## bevy_ecs::entity::unique_slice::SplitInclusive

*Type Alias*: `UniqueEntityEquivalentSliceIter<'a, T, slice::SplitInclusive<'a, T, P>>`

An iterator over subslices separated by elements that match a predicate
function.

This struct is created by [`UniqueEntityEquivalentSlice::split_inclusive`].



## bevy_ecs::entity::unique_slice::SplitInclusiveMut

*Type Alias*: `UniqueEntityEquivalentSliceIterMut<'a, T, slice::SplitInclusiveMut<'a, T, P>>`

An iterator over the mutable subslices of the vector which are separated
by elements that match `pred`. Unlike `SplitMut`, it contains the matched
parts in the ends of the subslices.

This struct is created by [`UniqueEntityEquivalentSlice::split_inclusive_mut`].



## bevy_ecs::entity::unique_slice::SplitMut

*Type Alias*: `UniqueEntityEquivalentSliceIterMut<'a, T, slice::SplitMut<'a, T, P>>`

An iterator over the mutable subslices of the vector which are separated
by elements that match `pred`.

This struct is created by [`UniqueEntityEquivalentSlice::split_mut`].



## bevy_ecs::entity::unique_slice::SplitN

*Type Alias*: `UniqueEntityEquivalentSliceIter<'a, T, slice::SplitN<'a, T, P>>`

An iterator over subslices separated by elements that match a predicate
function, limited to a given number of splits.

This struct is created by [`UniqueEntityEquivalentSlice::splitn`].



## bevy_ecs::entity::unique_slice::SplitNMut

*Type Alias*: `UniqueEntityEquivalentSliceIterMut<'a, T, slice::SplitNMut<'a, T, P>>`

An iterator over subslices separated by elements that match a predicate
function, limited to a given number of splits.

This struct is created by [`UniqueEntityEquivalentSlice::splitn_mut`].



## bevy_ecs::entity::unique_slice::UniqueEntityEquivalentSlice

*Struct*

A slice that contains only unique entities.

This can be obtained by slicing [`UniqueEntityEquivalentVec`].

When `T` is [`Entity`], use [`UniqueEntitySlice`].

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Methods:**

- `fn from_slice_unchecked(slice: &[T]) -> &Self` - Constructs a `UniqueEntityEquivalentSlice` from a [`&[T]`] unsafely.
- `fn from_slice_unchecked_mut(slice: & mut [T]) -> & mut Self` - Constructs a `UniqueEntityEquivalentSlice` from a [`&mut [T]`] unsafely.
- `fn as_inner(self: &Self) -> &[T]` - Casts to `self` to a standard slice.
- `fn from_boxed_slice_unchecked(slice: Box<[T]>) -> Box<Self>` - Constructs a `UniqueEntityEquivalentSlice` from a [`Box<[T]>`] unsafely.
- `fn as_boxed_inner(self: &Box<Self>) -> &Box<[T]>` - Casts a reference to `self` to the inner slice.
- `fn into_boxed_inner(self: Box<Self>) -> Box<[T]>` - Casts `self` to the inner slice.
- `fn from_arc_slice_unchecked(slice: Arc<[T]>) -> Arc<Self>` - Constructs a `UniqueEntityEquivalentSlice` from a [`Arc<[T]>`] unsafely.
- `fn into_arc_inner(this: Arc<Self>) -> Arc<[T]>` - Casts `self` to the inner slice.
- `fn from_rc_slice_unchecked(slice: Rc<[T]>) -> Rc<Self>`
- `fn into_rc_inner(self: Rc<Self>) -> Rc<[T]>` - Casts `self` to the inner slice.
- `fn split_first(self: &Self) -> Option<(&T, &Self)>` - Returns the first and all the rest of the elements of the slice, or `None` if it is empty.
- `fn split_last(self: &Self) -> Option<(&T, &Self)>` - Returns the last and all the rest of the elements of the slice, or `None` if it is empty.
- `fn first_chunk<const N>(self: &Self) -> Option<&UniqueEntityEquivalentArray<T, N>>` - Returns an array reference to the first `N` items in the slice.
- `fn split_first_chunk<const N>(self: &Self) -> Option<(&UniqueEntityEquivalentArray<T, N>, &UniqueEntityEquivalentSlice<T>)>` - Returns an array reference to the first `N` items in the slice and the remaining slice.
- `fn split_last_chunk<const N>(self: &Self) -> Option<(&UniqueEntityEquivalentSlice<T>, &UniqueEntityEquivalentArray<T, N>)>` - Returns an array reference to the last `N` items in the slice and the remaining slice.
- `fn last_chunk<const N>(self: &Self) -> Option<&UniqueEntityEquivalentArray<T, N>>` - Returns an array reference to the last `N` items in the slice.
- `fn get<I>(self: &Self, index: I) -> Option<&Self>` - Returns a reference to a subslice.
- `fn get_mut<I>(self: & mut Self, index: I) -> Option<& mut Self>` - Returns a mutable reference to a subslice.
- `fn get_unchecked<I>(self: &Self, index: I) -> &Self` - Returns a reference to a subslice, without doing bounds checking.
- `fn get_unchecked_mut<I>(self: & mut Self, index: I) -> & mut Self` - Returns a mutable reference to a subslice, without doing bounds checking.
- `fn as_mut_ptr(self: & mut Self) -> *mut T` - Returns an unsafe mutable pointer to the slice's buffer.
- `fn as_mut_ptr_range(self: & mut Self) -> Range<*mut T>` - Returns the two unsafe mutable pointers spanning the slice.
- `fn swap(self: & mut Self, a: usize, b: usize)` - Swaps two elements in the slice.
- `fn reverse(self: & mut Self)` - Reverses the order of elements in the slice, in place.
- `fn iter(self: &Self) -> Iter<T>` - Returns an iterator over the slice.
- `fn windows(self: &Self, size: usize) -> Windows<T>` - Returns an iterator over all contiguous windows of length
- `fn chunks(self: &Self, chunk_size: usize) -> Chunks<T>` - Returns an iterator over `chunk_size` elements of the slice at a time, starting at the
- `fn chunks_mut(self: & mut Self, chunk_size: usize) -> ChunksMut<T>` - Returns an iterator over `chunk_size` elements of the slice at a time, starting at the
- `fn chunks_exact(self: &Self, chunk_size: usize) -> ChunksExact<T>` - Returns an iterator over `chunk_size` elements of the slice at a time, starting at the
- `fn chunks_exact_mut(self: & mut Self, chunk_size: usize) -> ChunksExactMut<T>` - Returns an iterator over `chunk_size` elements of the slice at a time, starting at the
- `fn rchunks(self: &Self, chunk_size: usize) -> RChunks<T>` - Returns an iterator over `chunk_size` elements of the slice at a time, starting at the end
- `fn rchunks_mut(self: & mut Self, chunk_size: usize) -> RChunksMut<T>` - Returns an iterator over `chunk_size` elements of the slice at a time, starting at the end
- `fn rchunks_exact(self: &Self, chunk_size: usize) -> RChunksExact<T>` - Returns an iterator over `chunk_size` elements of the slice at a time, starting at the
- `fn rchunks_exact_mut(self: & mut Self, chunk_size: usize) -> RChunksExactMut<T>` - Returns an iterator over `chunk_size` elements of the slice at a time, starting at the end
- `fn chunk_by<F>(self: &Self, pred: F) -> ChunkBy<F, T>` - Returns an iterator over the slice producing non-overlapping runs
- `fn chunk_by_mut<F>(self: & mut Self, pred: F) -> ChunkByMut<F, T>` - Returns an iterator over the slice producing non-overlapping mutable
- `fn split_at(self: &Self, mid: usize) -> (&Self, &Self)` - Divides one slice into two at an index.
- `fn split_at_mut(self: & mut Self, mid: usize) -> (& mut Self, & mut Self)` - Divides one mutable slice into two at an index.
- `fn split_at_unchecked(self: &Self, mid: usize) -> (&Self, &Self)` - Divides one slice into two at an index, without doing bounds checking.
- `fn split_at_mut_unchecked(self: & mut Self, mid: usize) -> (& mut Self, & mut Self)` - Divides one mutable slice into two at an index, without doing bounds checking.
- `fn split_at_checked(self: &Self, mid: usize) -> Option<(&Self, &Self)>` - Divides one slice into two at an index, returning `None` if the slice is
- `fn split_at_mut_checked(self: & mut Self, mid: usize) -> Option<(& mut Self, & mut Self)>` - Divides one mutable slice into two at an index, returning `None` if the
- `fn split<F>(self: &Self, pred: F) -> Split<F, T>` - Returns an iterator over subslices separated by elements that match
- `fn split_mut<F>(self: & mut Self, pred: F) -> SplitMut<F, T>` - Returns an iterator over mutable subslices separated by elements that
- `fn split_inclusive<F>(self: &Self, pred: F) -> SplitInclusive<F, T>` - Returns an iterator over subslices separated by elements that match
- `fn split_inclusive_mut<F>(self: & mut Self, pred: F) -> SplitInclusiveMut<F, T>` - Returns an iterator over mutable subslices separated by elements that
- `fn rsplit<F>(self: &Self, pred: F) -> RSplit<F, T>` - Returns an iterator over subslices separated by elements that match
- `fn rsplit_mut<F>(self: & mut Self, pred: F) -> RSplitMut<F, T>` - Returns an iterator over mutable subslices separated by elements that
- `fn splitn<F>(self: &Self, n: usize, pred: F) -> SplitN<F, T>` - Returns an iterator over subslices separated by elements that match
- `fn splitn_mut<F>(self: & mut Self, n: usize, pred: F) -> SplitNMut<F, T>` - Returns an iterator over mutable subslices separated by elements that match
- `fn rsplitn<F>(self: &Self, n: usize, pred: F) -> RSplitN<F, T>` - Returns an iterator over subslices separated by elements that match
- `fn rsplitn_mut<F>(self: & mut Self, n: usize, pred: F) -> RSplitNMut<F, T>` - Returns an iterator over subslices separated by elements that match
- `fn sort_unstable(self: & mut Self)` - Sorts the slice **without** preserving the initial order of equal elements.
- `fn sort_unstable_by<F>(self: & mut Self, compare: F)` - Sorts the slice with a comparison function, **without** preserving the initial order of
- `fn sort_unstable_by_key<K, F>(self: & mut Self, f: F)` - Sorts the slice with a key extraction function, **without** preserving the initial order of
- `fn rotate_left(self: & mut Self, mid: usize)` - Rotates the slice in-place such that the first `mid` elements of the
- `fn rotate_right(self: & mut Self, mid: usize)` - Rotates the slice in-place such that the first `self.len() - k`
- `fn sort(self: & mut Self)` - Sorts the slice, preserving initial order of equal elements.
- `fn sort_by<F>(self: & mut Self, compare: F)` - Sorts the slice with a comparison function, preserving initial order of equal elements.
- `fn sort_by_key<K, F>(self: & mut Self, f: F)` - Sorts the slice with a key extraction function, preserving initial order of equal elements.
- `fn sort_by_cached_key<K, F>(self: & mut Self, f: F)`
- `fn to_vec(self: &Self) -> UniqueEntityEquivalentVec<T>` - Copies self into a new `UniqueEntityEquivalentVec`.
- `fn into_vec(self: Box<Self>) -> UniqueEntityEquivalentVec<T>` - Converts `self` into a vector without clones or allocation.

**Traits:** Eq

**Trait Implementations:**

- **IndexMut**
  - `fn index_mut(self: & mut Self, key: Range<usize>) -> & mut Self`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: RangeInclusive<usize>) -> & mut Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &[U; N]) -> bool`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[T]`
- **PartialEq**
  - `fn eq(self: &Self, other: &Vec<U>) -> bool`
- **ToOwned**
  - `fn to_owned(self: &Self) -> <Self as >::Owned`
- **Borrow**
  - `fn borrow(self: &Self) -> &[T]`
- **Index**
  - `fn index(self: &Self, key: (Bound<usize>, Bound<usize>)) -> &Self`
- **Index**
  - `fn index(self: &Self, key: Range<usize>) -> &Self`
- **Index**
  - `fn index(self: &Self, key: RangeFrom<usize>) -> &Self`
- **Index**
  - `fn index(self: &Self, key: RangeFull) -> &Self`
- **Index**
  - `fn index(self: &Self, key: RangeInclusive<usize>) -> &Self`
- **Index**
  - `fn index(self: &Self, key: RangeTo<usize>) -> &Self`
- **Index**
  - `fn index(self: &Self, key: RangeToInclusive<usize>) -> &Self`
- **Index**
  - `fn index(self: &Self, index: usize) -> &T`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: RangeFrom<usize>) -> & mut Self`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: RangeTo<usize>) -> & mut Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **AsRef**
  - `fn as_ref(self: &Self) -> &Self`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: (Bound<usize>, Bound<usize>)) -> & mut Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &UniqueEntityEquivalentVec<U>) -> bool`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: RangeFull) -> & mut Self`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: RangeToInclusive<usize>) -> & mut Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &UniqueEntityEquivalentArray<U, N>) -> bool`



## bevy_ecs::entity::unique_slice::UniqueEntityEquivalentSliceIter

*Struct*

An iterator that yields `&UniqueEntityEquivalentSlice`. Note that an entity may appear
in multiple slices, depending on the wrapped iterator.

**Generic Parameters:**
- 'a
- T
- I

**Methods:**

- `fn remainder(self: &Self) -> &'a UniqueEntityEquivalentSlice<T>` - Returns the remainder of the original slice that is not going to be
- `fn from_slice_iter_unchecked(iter: I) -> Self` - Constructs a [`UniqueEntityEquivalentSliceIter`] from a slice iterator unsafely.
- `fn into_inner(self: Self) -> I` - Returns the inner `I`.
- `fn as_inner(self: &Self) -> &I` - Returns a reference to the inner `I`.
- `fn as_mut_inner(self: & mut Self) -> & mut I` - Returns a mutable reference to the inner `I`.
- `fn remainder(self: &Self) -> &'a UniqueEntityEquivalentSlice<T>` - Returns the remainder of the original slice that is not going to be

**Traits:** ExactSizeIterator, FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[&'a UniqueEntityEquivalentSlice<T>]`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_ecs::entity::unique_slice::UniqueEntityEquivalentSliceIterMut

*Struct*

An iterator that yields `&mut UniqueEntityEquivalentSlice`. Note that an entity may appear
in multiple slices, depending on the wrapped iterator.

**Generic Parameters:**
- 'a
- T
- I

**Methods:**

- `fn from_mut_slice_iter_unchecked(iter: I) -> Self` - Constructs a [`UniqueEntityEquivalentSliceIterMut`] from a mutable slice iterator unsafely.
- `fn into_inner(self: Self) -> I` - Returns the inner `I`.
- `fn as_inner(self: &Self) -> &I` - Returns a reference to the inner `I`.
- `fn as_mut_inner(self: & mut Self) -> & mut I` - Returns a mutable reference to the inner `I`.
- `fn into_remainder(self: Self) -> &'a  mut UniqueEntityEquivalentSlice<T>` - Returns the remainder of the original slice that is not going to be
- `fn into_remainder(self: Self) -> &'a  mut UniqueEntityEquivalentSlice<T>` - Returns the remainder of the original slice that is not going to be

**Traits:** ExactSizeIterator, FusedIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut [&'a  mut UniqueEntityEquivalentSlice<T>]`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[&'a UniqueEntityEquivalentSlice<T>]`



## bevy_ecs::entity::unique_slice::UniqueEntitySlice

*Type Alias*: `UniqueEntityEquivalentSlice<super::Entity>`

A slice that contains only unique [`Entity`].

This is the default case of a [`UniqueEntityEquivalentSlice`].



## bevy_ecs::entity::unique_slice::Windows

*Type Alias*: `UniqueEntityEquivalentSliceIter<'a, T, slice::Windows<'a, T>>`

An iterator over overlapping subslices of length `size`.

This struct is created by [`UniqueEntityEquivalentSlice::windows`].



## bevy_ecs::entity::unique_slice::cast_slice_of_mut_unique_entity_slice_mut

*Function*

Casts a mutable slice of mutable entity slices to a slice of mutable [`UniqueEntityEquivalentSlice`]s.

# Safety

All elements in each of the cast slices must be unique.

```rust
fn cast_slice_of_mut_unique_entity_slice_mut<'a, 'b, T>(slice: &'b  mut [&'a  mut [T]]) -> &'b  mut [&'a  mut UniqueEntityEquivalentSlice<T>]
```



## bevy_ecs::entity::unique_slice::cast_slice_of_unique_entity_slice

*Function*

Casts a slice of entity slices to a slice of [`UniqueEntityEquivalentSlice`]s.

# Safety

All elements in each of the cast slices must be unique.

```rust
fn cast_slice_of_unique_entity_slice<'a, 'b, T>(slice: &'b [&'a [T]]) -> &'b [&'a UniqueEntityEquivalentSlice<T>]
```



## bevy_ecs::entity::unique_slice::cast_slice_of_unique_entity_slice_mut

*Function*

Casts a mutable slice of entity slices to a slice of [`UniqueEntityEquivalentSlice`]s.

# Safety

All elements in each of the cast slices must be unique.

```rust
fn cast_slice_of_unique_entity_slice_mut<'a, 'b, T>(slice: &'b  mut [&'a [T]]) -> &'b  mut [&'a UniqueEntityEquivalentSlice<T>]
```



## bevy_ecs::entity::unique_slice::from_mut

*Function*

Converts a reference to T into a slice of length 1 (without copying).

```rust
fn from_mut<T>(s: & mut T) -> & mut UniqueEntityEquivalentSlice<T>
```



## bevy_ecs::entity::unique_slice::from_raw_parts

*Function*

Forms a slice from a pointer and a length.

Equivalent to [`slice::from_raw_parts`].

# Safety

[`slice::from_raw_parts`] must be safe to call with `data` and `len`.
Additionally, all elements in the resulting slice must be unique.

```rust
fn from_raw_parts<'a, T>(data: *const T, len: usize) -> &'a UniqueEntityEquivalentSlice<T>
```



## bevy_ecs::entity::unique_slice::from_raw_parts_mut

*Function*

Performs the same functionality as [`from_raw_parts`], except that a mutable slice is returned.

Equivalent to [`slice::from_raw_parts_mut`].

# Safety

[`slice::from_raw_parts_mut`] must be safe to call with `data` and `len`.
Additionally, all elements in the resulting slice must be unique.

```rust
fn from_raw_parts_mut<'a, T>(data: *mut T, len: usize) -> &'a  mut UniqueEntityEquivalentSlice<T>
```



## bevy_ecs::entity::unique_slice::from_ref

*Function*

Converts a reference to T into a slice of length 1 (without copying).

```rust
fn from_ref<T>(s: &T) -> &UniqueEntityEquivalentSlice<T>
```



