**bevy_ecs > entity > unique_array**

# Module: entity::unique_array

## Contents

**Structs**

- [`UniqueEntityEquivalentArray`](#uniqueentityequivalentarray) - An array that contains only unique entities.

**Type Aliases**

- [`IntoIter`](#intoiter) - A by-value array iterator.
- [`UniqueEntityArray`](#uniqueentityarray) - An array that contains only unique [`Entity`].

---

## bevy_ecs::entity::unique_array::IntoIter

*Type Alias*: `super::UniqueEntityIter<array::IntoIter<T, N>>`

A by-value array iterator.

Equivalent to [`array::IntoIter`].



## bevy_ecs::entity::unique_array::UniqueEntityArray

*Type Alias*: `UniqueEntityEquivalentArray<super::Entity, N>`

An array that contains only unique [`Entity`].

This is the default case of a [`UniqueEntityEquivalentArray`].



## bevy_ecs::entity::unique_array::UniqueEntityEquivalentArray

*Struct*

An array that contains only unique entities.

It can be obtained through certain methods on [`UniqueEntityEquivalentSlice`],
and some [`TryFrom`] implementations.

When `T` is [`Entity`], use [`UniqueEntityArray`].

**Generic Parameters:**
- T
- const N

**Tuple Struct**: `()`

**Methods:**

- `fn from_array_unchecked(array: [T; N]) -> Self` - Constructs a `UniqueEntityEquivalentArray` from a [`[T; N]`] unsafely.
- `fn from_array_ref_unchecked(array: &[T; N]) -> &Self` - Constructs a `&UniqueEntityEquivalentArray` from a [`&[T; N]`] unsafely.
- `fn from_boxed_array_unchecked(array: Box<[T; N]>) -> Box<Self>` - Constructs a `Box<UniqueEntityEquivalentArray>` from a [`Box<[T; N]>`] unsafely.
- `fn into_boxed_inner(self: Box<Self>) -> Box<[T; N]>` - Casts `self` into the inner array.
- `fn from_arc_array_unchecked(slice: Arc<[T; N]>) -> Arc<Self>` - Constructs a `Arc<UniqueEntityEquivalentArray>` from a [`Arc<[T; N]>`] unsafely.
- `fn into_arc_inner(this: Arc<Self>) -> Arc<[T; N]>` - Casts `self` to the inner array.
- `fn from_rc_array_unchecked(slice: Rc<[T; N]>) -> Rc<Self>`
- `fn into_rc_inner(self: Rc<Self>) -> Rc<[T; N]>` - Casts `self` to the inner array.
- `fn into_inner(self: Self) -> [T; N]` - Return the inner array.
- `fn as_inner(self: &Self) -> &[T; N]` - Returns a reference to the inner array.
- `fn as_slice(self: &Self) -> &UniqueEntityEquivalentSlice<T>` - Returns a slice containing the entire array. Equivalent to `&s[..]`.
- `fn as_mut_slice(self: & mut Self) -> & mut UniqueEntityEquivalentSlice<T>` - Returns a mutable slice containing the entire array. Equivalent to
- `fn each_ref(self: &Self) -> UniqueEntityEquivalentArray<&T, N>` - Borrows each element and returns an array of references with the same

**Traits:** Eq, Copy

**Trait Implementations:**

- **From**
  - `fn from(value: & mut [T; 1]) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **From**
  - `fn from(value: [T; 0]) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Borrow**
  - `fn borrow(self: &Self) -> &UniqueEntityEquivalentSlice<T>`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: Range<usize>) -> & mut <Self as >::Output`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: RangeInclusive<usize>) -> & mut <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(value: &[T; 1]) -> Self`
- **From**
  - `fn from(value: & mut [T; 0]) -> Self`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **AsRef**
  - `fn as_ref(self: &Self) -> &UniqueEntityEquivalentSlice<T>`
- **BorrowMut**
  - `fn borrow_mut(self: & mut Self) -> & mut UniqueEntityEquivalentSlice<T>`
- **Index**
  - `fn index(self: &Self, key: (Bound<usize>, Bound<usize>)) -> &<Self as >::Output`
- **Index**
  - `fn index(self: &Self, key: Range<usize>) -> &<Self as >::Output`
- **Index**
  - `fn index(self: &Self, key: RangeFrom<usize>) -> &<Self as >::Output`
- **Index**
  - `fn index(self: &Self, key: RangeFull) -> &<Self as >::Output`
- **Index**
  - `fn index(self: &Self, key: RangeInclusive<usize>) -> &<Self as >::Output`
- **PartialEq**
  - `fn eq(self: &Self, other: &&UniqueEntityEquivalentSlice<U>) -> bool`
- **Index**
  - `fn index(self: &Self, key: RangeTo<usize>) -> &<Self as >::Output`
- **Index**
  - `fn index(self: &Self, key: RangeToInclusive<usize>) -> &<Self as >::Output`
- **Index**
  - `fn index(self: &Self, key: usize) -> &T`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: RangeFrom<usize>) -> & mut <Self as >::Output`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: RangeTo<usize>) -> & mut <Self as >::Output`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **From**
  - `fn from(value: &[T; 0]) -> Self`
- **TryFrom**
  - `fn try_from(value: &UniqueEntityEquivalentSlice<T>) -> Result<Self, <Self as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **TryFrom**
  - `fn try_from(value: & mut UniqueEntityEquivalentSlice<T>) -> Result<Self, <Self as >::Error>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **From**
  - `fn from(value: [T; 1]) -> Self`
- **Default**
  - `fn default() -> Self`
- **TryFrom**
  - `fn try_from(value: UniqueEntityEquivalentVec<T>) -> Result<Self, <Self as >::Error>`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut UniqueEntityEquivalentSlice<T>`
- **PartialEq**
  - `fn eq(self: &Self, other: &UniqueEntityEquivalentSlice<U>) -> bool`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: (Bound<usize>, Bound<usize>)) -> & mut <Self as >::Output`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: RangeFull) -> & mut <Self as >::Output`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: RangeToInclusive<usize>) -> & mut <Self as >::Output`



