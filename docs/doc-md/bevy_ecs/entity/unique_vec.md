**bevy_ecs > entity > unique_vec**

# Module: entity::unique_vec

## Contents

**Structs**

- [`UniqueEntityEquivalentVec`](#uniqueentityequivalentvec) - A `Vec` that contains only unique entities.

**Type Aliases**

- [`Drain`](#drain) - A draining iterator for [`UniqueEntityEquivalentVec<T>`].
- [`IntoIter`](#intoiter) - An iterator that moves out of a vector.
- [`Splice`](#splice) - A splicing iterator for [`UniqueEntityEquivalentVec`].
- [`UniqueEntityVec`](#uniqueentityvec) - A `Vec` that contains only unique [`Entity`].

---

## bevy_ecs::entity::unique_vec::Drain

*Type Alias*: `super::UniqueEntityIter<vec::Drain<'a, T>>`

A draining iterator for [`UniqueEntityEquivalentVec<T>`].

This struct is created by [`UniqueEntityEquivalentVec::drain`].
See its documentation for more.



## bevy_ecs::entity::unique_vec::IntoIter

*Type Alias*: `super::UniqueEntityIter<vec::IntoIter<T>>`

An iterator that moves out of a vector.

This `struct` is created by the [`IntoIterator::into_iter`] trait
method on [`UniqueEntityEquivalentVec`].



## bevy_ecs::entity::unique_vec::Splice

*Type Alias*: `super::UniqueEntityIter<vec::Splice<'a, I>>`

A splicing iterator for [`UniqueEntityEquivalentVec`].

This struct is created by [`UniqueEntityEquivalentVec::splice`].
See its documentation for more.



## bevy_ecs::entity::unique_vec::UniqueEntityEquivalentVec

*Struct*

A `Vec` that contains only unique entities.

"Unique" means that `x != y` holds for any 2 entities in this collection.
This is always true when less than 2 entities are present.

This type is best obtained by its `FromEntitySetIterator` impl, via either
`EntityIterator::collect_set` or `UniqueEntityEquivalentVec::from_entity_iter`.

While this type can be constructed via `Iterator::collect`, doing so is inefficient,
and not recommended.

When `T` is [`Entity`], use the [`UniqueEntityVec`] alias.

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Constructs a new, empty `UniqueEntityEquivalentVec<T>`.
- `fn with_capacity(capacity: usize) -> Self` - Constructs a new, empty `UniqueEntityEquivalentVec<T>` with at least the specified capacity.
- `fn from_raw_parts(ptr: *mut T, length: usize, capacity: usize) -> Self` - Creates a `UniqueEntityEquivalentVec<T>` directly from a pointer, a length, and a capacity.
- `fn from_vec_unchecked(vec: Vec<T>) -> Self` - Constructs a `UniqueEntityEquivalentVec` from a [`Vec<T>`] unsafely.
- `fn from_vec_ref_unchecked(vec: &Vec<T>) -> &Self` - Constructs a `UniqueEntityEquivalentVec` from a [`&Vec<T>`](Vec) unsafely.
- `fn from_vec_mut_unchecked(vec: & mut Vec<T>) -> & mut Self` - Constructs a `UniqueEntityEquivalentVec` from a [`&mut Vec<T>`](Vec) unsafely.
- `fn into_inner(self: Self) -> Vec<T>` - Returns the inner [`Vec<T>`].
- `fn as_vec(self: &Self) -> &Vec<T>` - Returns a reference to the inner [`Vec<T>`].
- `fn as_mut_vec(self: & mut Self) -> & mut Vec<T>` - Returns a mutable reference to the inner [`Vec<T>`].
- `fn capacity(self: &Self) -> usize` - Returns the total number of elements the vector can hold without
- `fn reserve(self: & mut Self, additional: usize)` - Reserves capacity for at least `additional` more elements to be inserted
- `fn reserve_exact(self: & mut Self, additional: usize)` - Reserves the minimum capacity for at least `additional` more elements to
- `fn try_reserve(self: & mut Self, additional: usize) -> Result<(), TryReserveError>` - Tries to reserve capacity for at least `additional` more elements to be inserted
- `fn try_reserve_exact(self: & mut Self, additional: usize) -> Result<(), TryReserveError>` - Tries to reserve the minimum capacity for at least `additional`
- `fn shrink_to_fit(self: & mut Self)` - Shrinks the capacity of the vector as much as possible.
- `fn shrink_to(self: & mut Self, min_capacity: usize)` - Shrinks the capacity of the vector with a lower bound.
- `fn into_boxed_slice(self: Self) -> Box<UniqueEntityEquivalentSlice<T>>` - Converts the vector into `Box<UniqueEntityEquivalentSlice<T>>`.
- `fn as_slice(self: &Self) -> &UniqueEntityEquivalentSlice<T>` - Extracts a slice containing the entire vector.
- `fn as_mut_slice(self: & mut Self) -> & mut UniqueEntityEquivalentSlice<T>` - Extracts a mutable slice of the entire vector.
- `fn truncate(self: & mut Self, len: usize)` - Shortens the vector, keeping the first `len` elements and dropping
- `fn as_ptr(self: &Self) -> *const T` - Returns a raw pointer to the vector's buffer, or a dangling raw pointer
- `fn as_mut_ptr(self: & mut Self) -> *mut T` - Returns a raw mutable pointer to the vector's buffer, or a dangling
- `fn set_len(self: & mut Self, new_len: usize)` - Forces the length of the vector to `new_len`.
- `fn swap_remove(self: & mut Self, index: usize) -> T` - Removes an element from the vector and returns it.
- `fn insert(self: & mut Self, index: usize, element: T)` - Inserts an element at position `index` within the vector, shifting all
- `fn remove(self: & mut Self, index: usize) -> T` - Removes and returns the element at position `index` within the vector,
- `fn retain<F>(self: & mut Self, f: F)` - Retains only the elements specified by the predicate.
- `fn retain_mut<F>(self: & mut Self, f: F)` - Retains only the elements specified by the predicate, passing a mutable reference to it.
- `fn dedup_by_key<F, K>(self: & mut Self, key: F)` - Removes all but the first of consecutive elements in the vector that resolve to the same
- `fn dedup_by<F>(self: & mut Self, same_bucket: F)` - Removes all but the first of consecutive elements in the vector satisfying a given equality
- `fn push(self: & mut Self, value: T)` - Appends an element to the back of a collection.
- `fn append(self: & mut Self, other: & mut UniqueEntityEquivalentVec<T>)` - Moves all the elements of `other` into `self`, leaving `other` empty.
- `fn pop(self: & mut Self) -> Option<T>` - Removes the last element from a vector and returns it, or [`None`] if it
- `fn drain<R>(self: & mut Self, range: R) -> Drain<T>` - Removes the specified range from the vector in bulk, returning all
- `fn clear(self: & mut Self)` - Clears the vector, removing all values.
- `fn len(self: &Self) -> usize` - Returns the number of elements in the vector, also referred to
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the vector contains no elements.
- `fn split_off(self: & mut Self, at: usize) -> Self` - Splits the collection into two at the given index.
- `fn resize_with<F>(self: & mut Self, new_len: usize, f: F)` - Resizes the `Vec` in-place so that `len` is equal to `new_len`.
- `fn leak<'a>(self: Self) -> &'a  mut UniqueEntityEquivalentSlice<T>` - Consumes and leaks the Vec, returning a mutable reference to the contents, `&'a mut UniqueEntityEquivalentSlice<T>`.
- `fn spare_capacity_mut(self: & mut Self) -> & mut [MaybeUninit<T>]` - Returns the remaining spare capacity of the vector as a slice of
- `fn splice<R, I>(self: & mut Self, range: R, replace_with: I) -> Splice<<I as IntoIterator>::IntoIter>` - Creates a splicing iterator that replaces the specified range in the vector

**Traits:** Eq

**Trait Implementations:**

- **From**
  - `fn from(value: Cow<UniqueEntityEquivalentSlice<T>>) -> Self`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: RangeFrom<usize>) -> & mut <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &&UniqueEntityEquivalentArray<U, N>) -> bool`
- **From**
  - `fn from(value: & mut [T; 1]) -> Self`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: RangeTo<usize>) -> & mut <Self as >::Output`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut UniqueEntityEquivalentSlice<T>`
- **From**
  - `fn from(value: &UniqueEntityEquivalentArray<T, N>) -> Self`
- **From**
  - `fn from(value: [T; 0]) -> Self`
- **BorrowMut**
  - `fn borrow_mut(self: & mut Self) -> & mut UniqueEntityEquivalentSlice<T>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &UniqueEntityEquivalentSlice<U>) -> bool`
- **From**
  - `fn from(value: Box<UniqueEntityEquivalentSlice<T>>) -> Self`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **AsRef**
  - `fn as_ref(self: &Self) -> &Vec<T>`
- **FromIterator**
  - `fn from_iter<I>(iter: I) -> Self` - This impl only uses `Eq` to validate uniqueness, resulting in O(n^2) complexity.
- **Borrow**
  - `fn borrow(self: &Self) -> &[T]`
- **PartialEq**
  - `fn eq(self: &Self, other: && mut [U]) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, other: &[U]) -> bool`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: (Bound<usize>, Bound<usize>)) -> & mut <Self as >::Output`
- **From**
  - `fn from(value: &[T; 1]) -> Self`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: RangeFull) -> & mut <Self as >::Output`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: && mut UniqueEntityEquivalentArray<U, N>) -> bool`
- **From**
  - `fn from(value: & mut [T; 0]) -> Self`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: RangeToInclusive<usize>) -> & mut <Self as >::Output`
- **AsRef**
  - `fn as_ref(self: &Self) -> &UniqueEntityEquivalentSlice<T>`
- **From**
  - `fn from(value: & mut UniqueEntityEquivalentArray<T, N>) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &&UniqueEntityEquivalentSlice<U>) -> bool`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **From**
  - `fn from(value: &UniqueEntityEquivalentSlice<T>) -> Self`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut UniqueEntityEquivalentVec<T>`
- **Borrow**
  - `fn borrow(self: &Self) -> &Vec<T>`
- **Extend**
  - `fn extend<I>(self: & mut Self, iter: I)` - Use with caution, because this impl only uses `Eq` to validate uniqueness,
- **PartialEq**
  - `fn eq(self: &Self, other: &Vec<U>) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, other: &&[U; N]) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, other: &[U; N]) -> bool`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: Range<usize>) -> & mut <Self as >::Output`
- **From**
  - `fn from(value: &[T; 0]) -> Self`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: RangeInclusive<usize>) -> & mut <Self as >::Output`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &UniqueEntityEquivalentArray<U, N>) -> bool`
- **From**
  - `fn from(value: [T; 1]) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Borrow**
  - `fn borrow(self: &Self) -> &UniqueEntityEquivalentSlice<T>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **From**
  - `fn from(value: UniqueEntityEquivalentArray<T, N>) -> Self`
- **FromEntitySetIterator**
  - `fn from_entity_set_iter<I>(iter: I) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: && mut UniqueEntityEquivalentSlice<U>) -> bool`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **From**
  - `fn from(value: & mut UniqueEntityEquivalentSlice<T>) -> Self`
- **AsRef**
  - `fn as_ref(self: &Self) -> &Self`
- **From**
  - `fn from(value: BTreeSet<T>) -> Self`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[T]`
- **Extend**
  - `fn extend<I>(self: & mut Self, iter: I)` - Use with caution, because this impl only uses `Eq` to validate uniqueness,
- **PartialEq**
  - `fn eq(self: &Self, other: &&[U]) -> bool`
- **Index**
  - `fn index(self: &Self, key: (Bound<usize>, Bound<usize>)) -> &<Self as >::Output`
- **Index**
  - `fn index(self: &Self, key: Range<usize>) -> &<Self as >::Output`
- **PartialEq**
  - `fn eq(self: &Self, other: && mut [U; N]) -> bool`
- **Index**
  - `fn index(self: &Self, key: RangeFrom<usize>) -> &<Self as >::Output`
- **Index**
  - `fn index(self: &Self, key: RangeFull) -> &<Self as >::Output`
- **Index**
  - `fn index(self: &Self, key: RangeInclusive<usize>) -> &<Self as >::Output`
- **Index**
  - `fn index(self: &Self, key: RangeTo<usize>) -> &<Self as >::Output`
- **Index**
  - `fn index(self: &Self, key: RangeToInclusive<usize>) -> &<Self as >::Output`
- **Index**
  - `fn index(self: &Self, key: usize) -> &T`



## bevy_ecs::entity::unique_vec::UniqueEntityVec

*Type Alias*: `UniqueEntityEquivalentVec<super::Entity>`

A `Vec` that contains only unique [`Entity`].

This is the default case of a [`UniqueEntityEquivalentVec`].



