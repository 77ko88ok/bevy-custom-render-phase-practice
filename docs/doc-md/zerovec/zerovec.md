**zerovec > zerovec**

# Module: zerovec

## Contents

**Structs**

- [`ZeroVec`](#zerovec) - A zero-copy, byte-aligned vector for fixed-width types.

---

## zerovec::zerovec::ZeroVec

*Struct*

A zero-copy, byte-aligned vector for fixed-width types.

`ZeroVec<T>` is designed as a drop-in replacement for `Vec<T>` in situations where it is
desirable to borrow data from an unaligned byte slice, such as zero-copy deserialization.

`T` must implement [`AsULE`], which is auto-implemented for a number of built-in types,
including all fixed-width multibyte integers. For variable-width types like [`str`],
see [`VarZeroVec`](crate::VarZeroVec). [`zerovec::make_ule`](crate::make_ule) may
be used to automatically implement [`AsULE`] for a type and generate the underlying [`ULE`] type.

Typically, the zero-copy equivalent of a `Vec<T>` will simply be `ZeroVec<'a, T>`.

Most of the methods on `ZeroVec<'a, T>` come from its [`Deref`] implementation to [`ZeroSlice<T>`](ZeroSlice).

For creating zero-copy vectors of fixed-size types, see [`VarZeroVec`](crate::VarZeroVec).

`ZeroVec<T>` behaves much like [`Cow`](alloc::borrow::Cow), where it can be constructed from
owned data (and then mutated!) but can also borrow from some buffer.

# Example

```
use zerovec::ZeroVec;

// The little-endian bytes correspond to the numbers on the following line.
let nums: &[u16] = &[211, 281, 421, 461];

#[derive(serde::Serialize, serde::Deserialize)]
struct Data<'a> {
    #[serde(borrow)]
    nums: ZeroVec<'a, u16>,
}

// The owned version will allocate
let data = Data {
    nums: ZeroVec::alloc_from_slice(nums),
};
let bincode_bytes =
    bincode::serialize(&data).expect("Serialization should be successful");

// Will deserialize without allocations
let deserialized: Data = bincode::deserialize(&bincode_bytes)
    .expect("Deserialization should be successful");

// This deserializes without allocation!
assert!(!deserialized.nums.is_owned());
assert_eq!(deserialized.nums.get(2), Some(421));
assert_eq!(deserialized.nums, nums);
```

[`ule`]: crate::ule

# How it Works

`ZeroVec<T>` represents a slice of `T` as a slice of `T::ULE`. The difference between `T` and
`T::ULE` is that `T::ULE` must be encoded in little-endian with 1-byte alignment. When accessing
items from `ZeroVec<T>`, we fetch the `T::ULE`, convert it on the fly to `T`, and return `T` by
value.

Benchmarks can be found in the project repository, with some results found in the [crate-level documentation](crate).

See [the design doc](https://github.com/unicode-org/icu4x/blob/main/utils/zerovec/design_doc.md) for more details.

**Generic Parameters:**
- 'a
- T

**Methods:**

- `fn try_into_parsed<T>(self: Self) -> Result<ZeroVec<'a, T>, UleError>` - Converts a `ZeroVec<u8>` into a `ZeroVec<T>`, retaining the current ownership model.
- `fn new() -> Self` - Creates a new, borrowed, empty `ZeroVec<T>`.
- `fn const_len(self: &Self) -> usize` - Same as `ZeroSlice::len`, which is available through `Deref` and not `const`.
- `fn new_owned(vec: Vec<<T as >::ULE>) -> Self` - Creates a new owned [`ZeroVec`] using an existing
- `fn new_borrowed(slice: &'a [<T as >::ULE]) -> Self` - Creates a new borrowed [`ZeroVec`] using an existing
- `fn with_capacity(capacity: usize) -> Self` - Creates a new, owned, empty `ZeroVec<T>`, with a certain capacity pre-allocated.
- `fn parse_bytes(bytes: &'a [u8]) -> Result<Self, UleError>` - Parses a `&[u8]` buffer into a `ZeroVec<T>`.
- `fn from_bytes_unchecked(bytes: &'a [u8]) -> Self` - Uses a `&[u8]` buffer as a `ZeroVec<T>` without any verification.
- `fn into_bytes(self: Self) -> ZeroVec<'a, u8>` - Converts a `ZeroVec<T>` into a `ZeroVec<u8>`, retaining the current ownership model.
- `fn as_slice(self: &Self) -> &ZeroSlice<T>` - Returns this [`ZeroVec`] as a [`ZeroSlice`].
- `fn cast<P>(self: Self) -> ZeroVec<'a, P>` - Casts a `ZeroVec<T>` to a compatible `ZeroVec<P>`.
- `fn try_into_converted<P>(self: Self) -> Result<ZeroVec<'a, P>, UleError>` - Converts a `ZeroVec<T>` into a `ZeroVec<P>`, retaining the current ownership model.
- `fn is_owned(self: &Self) -> bool` - Check if this type is fully owned
- `fn as_maybe_borrowed(self: &Self) -> Option<&'a ZeroSlice<T>>` - If this is a borrowed [`ZeroVec`], return it as a slice that covers
- `fn owned_capacity(self: &Self) -> Option<NonZeroUsize>` - If the [`ZeroVec`] is owned, returns the capacity of the vector.
- `fn for_each_mut<impl FnMut(&mut T)>(self: & mut Self, f: impl Trait)` - Mutates each element according to a given function, meant to be
- `fn try_for_each_mut<E, impl FnMut(&mut T) -> Result<(), E>>(self: & mut Self, f: impl Trait) -> Result<(), E>` - Same as [`ZeroVec::for_each_mut()`], but bubbles up errors.
- `fn into_owned(self: Self) -> ZeroVec<'static, T>` - Converts a borrowed [`ZeroVec`] to an owned [`ZeroVec`]. No-op if already owned.
- `fn with_mut<R, impl FnOnce(&mut Vec<T::ULE>) -> R>(self: & mut Self, f: impl Trait) -> R` - Allows the [`ZeroVec`] to be mutated by converting it to an owned variant, and producing
- `fn to_mut_slice(self: & mut Self) -> & mut [<T as >::ULE]` - Allows the [`ZeroVec`] to be mutated by converting it to an owned variant (if necessary)
- `fn clear(self: & mut Self)` - Remove all elements from this [`ZeroVec`] and reset it to an empty borrowed state.
- `fn take_first(self: & mut Self) -> Option<T>` - Removes the first element of the [`ZeroVec`]. The [`ZeroVec`] remains in the same
- `fn take_last(self: & mut Self) -> Option<T>` - Removes the last element of the [`ZeroVec`]. The [`ZeroVec`] remains in the same
- `fn into_cow(self: Self) -> Cow<'a, [<T as >::ULE]>` - Converts the type into a `Cow<'a, [T::ULE]>`, which is
- `fn truncated(self: Self, max: usize) -> Self` - Truncates this vector to `min(self.len(), max)`.
- `fn alloc_from_slice(other: &[T]) -> Self` - Creates a `ZeroVec<T>` from a `&[T]` by allocating memory.
- `fn to_vec(self: &Self) -> Vec<T>` - Creates a `Vec<T>` from a `ZeroVec<T>`.
- `fn try_from_slice(slice: &'a [T]) -> Option<Self>` - Attempts to create a `ZeroVec<'a, T>` from a `&'a [T]` by borrowing the argument.
- `fn from_slice_or_alloc(slice: &'a [T]) -> Self` - Creates a `ZeroVec<'a, T>` from a `&'a [T]`, either by borrowing the argument or by

**Traits:** Eq, Sync, Send

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &[T; N]) -> bool`
- **EncodeAsVarULE**
  - `fn encode_var_ule_as_slices<R, impl FnOnce(&[&[u8]]) -> R>(self: &Self, _: impl Trait) -> R`
  - `fn encode_var_ule_len(self: &Self) -> usize`
  - `fn encode_var_ule_write(self: &Self, dst: & mut [u8])`
- **Yokeable**
  - `fn transform(self: &'a Self) -> &'a <Self as >::Output`
  - `fn transform_owned(self: Self) -> <Self as >::Output`
  - `fn make(from: <Self as >::Output) -> Self`
  - `fn transform_mut<F>(self: &'a  mut Self, f: F)`
- **From**
  - `fn from(other: Vec<<T as >::ULE>) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &&[T]) -> bool`
- **From**
  - `fn from(other: &'a [<T as >::ULE]) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &[T]) -> bool`
- **AsRef**
  - `fn as_ref(self: &Self) -> &ZeroSlice<T>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[<T as >::ULE]`
- **PartialEq**
  - `fn eq(self: &Self, other: &ZeroSlice<T>) -> bool`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &ZeroVec<'b, T>) -> bool`
- **MutableZeroVecLike**
  - `fn zvl_insert(self: & mut Self, index: usize, value: &T)`
  - `fn zvl_remove(self: & mut Self, index: usize) -> T`
  - `fn zvl_replace(self: & mut Self, index: usize, value: &T) -> T`
  - `fn zvl_push(self: & mut Self, value: &T)`
  - `fn zvl_with_capacity(cap: usize) -> Self`
  - `fn zvl_clear(self: & mut Self)`
  - `fn zvl_reserve(self: & mut Self, addl: usize)`
  - `fn owned_as_t(o: &<Self as >::OwnedType) -> &T`
  - `fn zvl_from_borrowed(b: &'a ZeroSlice<T>) -> Self`
  - `fn zvl_as_borrowed_inner(self: &Self) -> Option<&'a ZeroSlice<T>>`
  - `fn zvl_permute(self: & mut Self, permutation: & mut [usize])`
- **ZeroFrom**
  - `fn zero_from(other: &'zf ZeroSlice<T>) -> Self`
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
- **ZeroFrom**
  - `fn zero_from(other: &'zf ZeroVec<T>) -> Self`
- **FromIterator**
  - `fn from_iter<I>(iter: I) -> Self` - Creates an owned [`ZeroVec`] from an iterator of values.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`



