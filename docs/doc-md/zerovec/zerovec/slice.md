**zerovec > zerovec > slice**

# Module: zerovec::slice

## Contents

**Structs**

- [`ZeroSlice`](#zeroslice) - A zero-copy "slice", i.e. the zero-copy version of `[T]`.
- [`ZeroSliceIter`](#zerosliceiter) - An iterator over elements in a [`ZeroSlice`]

---

## zerovec::zerovec::slice::ZeroSlice

*Struct*

A zero-copy "slice", i.e. the zero-copy version of `[T]`.

This behaves
similarly to [`ZeroVec<T>`], however [`ZeroVec<T>`] is allowed to contain
owned data and as such is ideal for deserialization since most human readable
serialization formats cannot unconditionally deserialize zero-copy.

This type can be used inside [`VarZeroVec<T>`](crate::VarZeroVec) and [`ZeroMap`](crate::ZeroMap):
This essentially allows for the construction of zero-copy types isomorphic to `Vec<Vec<T>>` by instead
using `VarZeroVec<ZeroSlice<T>>`. See the [`VarZeroVec`](crate::VarZeroVec) docs for an example.

# Examples

Const-construct a [`ZeroSlice`] of u16:

```
use zerovec::ule::AsULE;
use zerovec::ZeroSlice;

const DATA: &ZeroSlice<u16> =
    ZeroSlice::<u16>::from_ule_slice(&<u16 as AsULE>::ULE::from_array([
        211, 281, 421, 32973,
    ]));

assert_eq!(DATA.get(1), Some(281));
```

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Methods:**

- `fn new_empty() -> &'static Self` - Returns an empty slice.
- `fn as_zerovec(self: &Self) -> ZeroVec<T>` - Get this [`ZeroSlice`] as a borrowed [`ZeroVec`]
- `fn parse_bytes(bytes: &[u8]) -> Result<&Self, UleError>` - Attempt to construct a `&ZeroSlice<T>` from a byte slice, returning an error
- `fn from_bytes_unchecked(bytes: &[u8]) -> &Self` - Uses a `&[u8]` buffer as a `ZeroVec<T>` without any verification.
- `fn from_ule_slice(slice: &[<T as >::ULE]) -> &Self` - Construct a `&ZeroSlice<T>` from a slice of ULEs.
- `fn from_boxed_slice(slice: Box<[<T as >::ULE]>) -> Box<Self>` - Construct a `Box<ZeroSlice<T>>` from a boxed slice of ULEs
- `fn as_bytes(self: &Self) -> &[u8]` - Returns this slice as its underlying `&[u8]` byte buffer representation.
- `fn as_ule_slice(self: &Self) -> &[<T as >::ULE]` - Dereferences this slice as `&[T::ULE]`.
- `fn len(self: &Self) -> usize` - Returns the number of elements in this slice.
- `fn is_empty(self: &Self) -> bool` - Returns whether this slice is empty.
- `fn try_from_bytes(bytes: &[u8]) -> Result<&Self, UleError>` - This function can be used for constructing [`ZeroVec`](crate::ZeroVec)s in a `const` context, avoiding
- `fn try_from_bytes(bytes: &[u8]) -> Result<&Self, UleError>` - This function can be used for constructing [`ZeroVec`](crate::ZeroVec)s in a `const` context, avoiding
- `fn try_from_bytes(bytes: &[u8]) -> Result<&Self, UleError>` - This function can be used for constructing [`ZeroVec`](crate::ZeroVec)s in a `const` context, avoiding
- `fn binary_search(self: &Self, x: &T) -> Result<usize, usize>` - Binary searches a sorted `ZeroVec<T>` for the given element. For more information, see
- `fn try_from_bytes(bytes: &[u8]) -> Result<&Self, UleError>` - This function can be used for constructing [`ZeroVec`](crate::ZeroVec)s in a `const` context, avoiding
- `fn try_from_bytes(bytes: &[u8]) -> Result<&Self, UleError>` - This function can be used for constructing [`ZeroVec`](crate::ZeroVec)s in a `const` context, avoiding
- `fn try_from_bytes(bytes: &[u8]) -> Result<&Self, UleError>` - This function can be used for constructing [`ZeroVec`](crate::ZeroVec)s in a `const` context, avoiding
- `fn get(self: &Self, index: usize) -> Option<T>` - Gets the element at the specified index. Returns `None` if out of range.
- `fn get_as_array<const N>(self: &Self) -> Option<[T; N]>` - Gets the entire slice as an array of length `N`. Returns `None` if the slice
- `fn get_subslice(self: &Self, range: Range<usize>) -> Option<&ZeroSlice<T>>` - Gets a subslice of elements within a certain range. Returns `None` if the range
- `fn get_ule_ref(self: &Self, index: usize) -> Option<&<T as >::ULE>` - Get a borrowed reference to the underlying ULE type at a specified index.
- `fn cast<P>(self: &Self) -> &ZeroSlice<P>` - Casts a `ZeroSlice<T>` to a compatible `ZeroSlice<P>`.
- `fn try_as_converted<P>(self: &Self) -> Result<&ZeroSlice<P>, UleError>` - Converts a `&ZeroSlice<T>` into a `&ZeroSlice<P>`.
- `fn first(self: &Self) -> Option<T>` - Gets the first element. Returns `None` if empty.
- `fn last(self: &Self) -> Option<T>` - Gets the last element. Returns `None` if empty.
- `fn iter<'a>(self: &'a Self) -> ZeroSliceIter<'a, T>` - Gets an iterator over the elements.
- `fn split_first(self: &Self) -> Option<(T, &ZeroSlice<T>)>` - Returns a tuple with the first element and a subslice of the remaining elements.
- `fn try_from_bytes(bytes: &[u8]) -> Result<&Self, UleError>` - This function can be used for constructing [`ZeroVec`](crate::ZeroVec)s in a `const` context, avoiding
- `fn try_from_bytes(bytes: &[u8]) -> Result<&Self, UleError>` - This function can be used for constructing [`ZeroVec`](crate::ZeroVec)s in a `const` context, avoiding
- `fn try_from_bytes(bytes: &[u8]) -> Result<&Self, UleError>` - This function can be used for constructing [`ZeroVec`](crate::ZeroVec)s in a `const` context, avoiding
- `fn try_from_bytes(bytes: &[u8]) -> Result<&Self, UleError>` - This function can be used for constructing [`ZeroVec`](crate::ZeroVec)s in a `const` context, avoiding
- `fn try_from_bytes(bytes: &[u8]) -> Result<&Self, UleError>` - This function can be used for constructing [`ZeroVec`](crate::ZeroVec)s in a `const` context, avoiding
- `fn try_from_bytes(bytes: &[u8]) -> Result<&Self, UleError>` - This function can be used for constructing [`ZeroVec`](crate::ZeroVec)s in a `const` context, avoiding
- `fn try_from_bytes(bytes: &[u8]) -> Result<&Self, UleError>` - This function can be used for constructing [`ZeroVec`](crate::ZeroVec)s in a `const` context, avoiding
- `fn binary_search_by<impl FnMut(T) -> Ordering>(self: &Self, predicate: impl Trait) -> Result<usize, usize>` - Binary searches a sorted `ZeroVec<T>` based on a given predicate. For more information, see

**Traits:** Eq, ZeroMapKV

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &ZeroSlice<T>) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &[T; N]) -> bool`
- **ZeroVecLike**
  - `fn zvl_new_borrowed() -> &'static <Self as >::SliceVariant`
  - `fn zvl_binary_search(self: &Self, k: &T) -> Result<usize, usize>`
  - `fn zvl_binary_search_in_range(self: &Self, k: &T, range: Range<usize>) -> Option<Result<usize, usize>>`
  - `fn zvl_binary_search_by<impl FnMut(&T) -> Ordering>(self: &Self, predicate: impl Trait) -> Result<usize, usize>`
  - `fn zvl_binary_search_in_range_by<impl FnMut(&T) -> Ordering>(self: &Self, predicate: impl Trait, range: Range<usize>) -> Option<Result<usize, usize>>`
  - `fn zvl_get(self: &Self, index: usize) -> Option<&<T as >::ULE>`
  - `fn zvl_len(self: &Self) -> usize`
  - `fn zvl_as_borrowed(self: &Self) -> &ZeroSlice<T>`
  - `fn zvl_get_as_t<R, impl FnOnce(&T) -> R>(g: &<Self as >::GetType, f: impl Trait) -> R`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &&[T]) -> bool`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &[T]) -> bool`
- **VarULE**
  - `fn validate_bytes(bytes: &[u8]) -> Result<(), UleError>`
  - `fn from_bytes_unchecked(bytes: &[u8]) -> &Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &ZeroVec<'a, T>) -> bool`



## zerovec::zerovec::slice::ZeroSliceIter

*Struct*

An iterator over elements in a [`ZeroSlice`]

**Generic Parameters:**
- 'a
- T

**Tuple Struct**: `()`

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<T>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<T>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`



