**zerovec > varzerovec > vec**

# Module: varzerovec::vec

## Contents

**Structs**

- [`VarZeroVec`](#varzerovec) - A zero-copy, byte-aligned vector for variable-width types.

---

## zerovec::varzerovec::vec::VarZeroVec

*Struct*

A zero-copy, byte-aligned vector for variable-width types.

`VarZeroVec<T>` is designed as a drop-in replacement for `Vec<T>` in situations where it is
desirable to borrow data from an unaligned byte slice, such as zero-copy deserialization, and
where `T`'s data is variable-length (e.g. `String`)

`T` must implement [`VarULE`], which is already implemented for [`str`] and `[u8]`. For storing more
complicated series of elements, it is implemented on `ZeroSlice<T>` as well as `VarZeroSlice<T>`
for nesting. [`zerovec::make_varule`](crate::make_varule) may be used to generate
a dynamically-sized [`VarULE`] type and conversions to and from a custom type.

For example, here are some owned types and their zero-copy equivalents:

- `Vec<String>`: `VarZeroVec<'a, str>`
- `Vec<Vec<u8>>>`: `VarZeroVec<'a, [u8]>`
- `Vec<Vec<u32>>`: `VarZeroVec<'a, ZeroSlice<u32>>`
- `Vec<Vec<String>>`: `VarZeroVec<'a, VarZeroSlice<str>>`

Most of the methods on `VarZeroVec<'a, T>` come from its [`Deref`] implementation to [`VarZeroSlice<T>`](VarZeroSlice).

For creating zero-copy vectors of fixed-size types, see [`ZeroVec`](crate::ZeroVec).

`VarZeroVec<T>` behaves much like [`Cow`](alloc::borrow::Cow), where it can be constructed from
owned data (and then mutated!) but can also borrow from some buffer.

The `F` type parameter is a [`VarZeroVecFormat`] (see its docs for more details), which can be used to select the
precise format of the backing buffer with various size and performance tradeoffs. It defaults to [`Index16`].

# Bytes and Equality

Two [`VarZeroVec`]s are equal if and only if their bytes are equal, as described in the trait
[`VarULE`]. However, we do not guarantee stability of byte equality or serialization format
across major SemVer releases.

To compare a [`Vec<T>`] to a [`VarZeroVec<T>`], it is generally recommended to use
[`Iterator::eq`], since it is somewhat expensive at runtime to convert from a [`Vec<T>`] to a
[`VarZeroVec<T>`] or vice-versa.

Prior to zerovec reaching 1.0, the precise byte representation of [`VarZeroVec`] is still
under consideration, with different options along the space-time spectrum. See
[#1410](https://github.com/unicode-org/icu4x/issues/1410).

# Example

```rust
use zerovec::VarZeroVec;

// The little-endian bytes correspond to the list of strings.
let strings = vec!["w", "ω", "文", "𑄃"];

#[derive(serde::Serialize, serde::Deserialize)]
struct Data<'a> {
    #[serde(borrow)]
    strings: VarZeroVec<'a, str>,
}

let data = Data {
    strings: VarZeroVec::from(&strings),
};

let bincode_bytes =
    bincode::serialize(&data).expect("Serialization should be successful");

// Will deserialize without allocations
let deserialized: Data = bincode::deserialize(&bincode_bytes)
    .expect("Deserialization should be successful");

assert_eq!(deserialized.strings.get(2), Some("文"));
assert_eq!(deserialized.strings, &*strings);
```

Here's another example with `ZeroSlice<T>` (similar to `[T]`):

```rust
use zerovec::VarZeroVec;
use zerovec::ZeroSlice;

// The structured list correspond to the list of integers.
let numbers: &[&[u32]] = &[
    &[12, 25, 38],
    &[39179, 100],
    &[42, 55555],
    &[12345, 54321, 9],
];

#[derive(serde::Serialize, serde::Deserialize)]
struct Data<'a> {
    #[serde(borrow)]
    vecs: VarZeroVec<'a, ZeroSlice<u32>>,
}

let data = Data {
    vecs: VarZeroVec::from(numbers),
};

let bincode_bytes =
    bincode::serialize(&data).expect("Serialization should be successful");

let deserialized: Data = bincode::deserialize(&bincode_bytes)
    .expect("Deserialization should be successful");

assert_eq!(deserialized.vecs[0].get(1).unwrap(), 25);
assert_eq!(deserialized.vecs[1], *numbers[1]);
```

[`VarZeroVec`]s can be nested infinitely via a similar mechanism, see the docs of [`VarZeroSlice`]
for more information.

# How it Works

`VarZeroVec<T>`, when used with non-human-readable serializers (like `bincode`), will
serialize to a specially formatted list of bytes. The format is:

-  2 bytes for `length` (interpreted as a little-endian u16)
- `2 * (length - 1)` bytes of `indices` (interpreted as little-endian u16s)
- Remaining bytes for actual `data`

The format is tweakable by setting the `F` parameter, by default it uses u16 indices and lengths but other
`VarZeroVecFormat` types can set other sizes.

Each element in the `indices` array points to the ending index of its corresponding
data part in the `data` list. The starting index can be calculated from the ending index
of the next element (or 0 for the first element). The last ending index, not stored in the array, is
the length of the `data` segment.

See [the design doc](https://github.com/unicode-org/icu4x/blob/main/utils/zerovec/design_doc.md) for more details.

[`ule`]: crate::ule

**Generic Parameters:**
- 'a
- T
- F

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Creates a new, empty `VarZeroVec<T>`.
- `fn parse_bytes(slice: &'a [u8]) -> Result<Self, UleError>` - Parse a [`VarZeroVec`] from a slice of the appropriate format
- `fn from_bytes_unchecked(bytes: &'a [u8]) -> Self` - Uses a `&[u8]` buffer as a `VarZeroVec<T>` without any verification.
- `fn make_mut(self: & mut Self) -> & mut VarZeroVecOwned<T, F>` - Convert this into a mutable vector of the owned `T` type, cloning if necessary.
- `fn into_owned(self: Self) -> VarZeroVec<'static, T, F>` - Converts a borrowed [`VarZeroVec`] to an owned [`VarZeroVec`]. No-op if already owned.
- `fn as_slice(self: &Self) -> &VarZeroSlice<T, F>` - Obtain this [`VarZeroVec`] as a [`VarZeroSlice`]
- `fn into_bytes(self: Self) -> Vec<u8>` - Takes the byte vector representing the encoded data of this [`VarZeroVec`]. If borrowed,
- `fn is_owned(self: &Self) -> bool` - Return whether the [`VarZeroVec`] is operating on owned or borrowed

**Traits:** Eq

**Trait Implementations:**

- **From**
  - `fn from(elements: &Vec<A>) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &[A; N]) -> bool`
- **From**
  - `fn from(other: VarZeroVecOwned<T, F>) -> Self`
- **EncodeAsVarULE**
  - `fn encode_var_ule_as_slices<R, impl FnOnce(&[&[u8]]) -> R>(self: &Self, _: impl Trait) -> R`
  - `fn encode_var_ule_len(self: &Self) -> usize`
  - `fn encode_var_ule_write(self: &Self, dst: & mut [u8])`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &VarZeroVec<'b, T, F>) -> bool`
- **Deref**
  - `fn deref(self: &Self) -> &VarZeroSlice<T, F>`
- **PartialEq**
  - `fn eq(self: &Self, other: &&[A]) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **From**
  - `fn from(elements: &[A; N]) -> Self`
- **ZeroFrom**
  - `fn zero_from(other: &'zf VarZeroVec<T, F>) -> Self`
- **MutableZeroVecLike**
  - `fn zvl_insert(self: & mut Self, index: usize, value: &T)`
  - `fn zvl_remove(self: & mut Self, index: usize) -> Box<T>`
  - `fn zvl_replace(self: & mut Self, index: usize, value: &T) -> Box<T>`
  - `fn zvl_push(self: & mut Self, value: &T)`
  - `fn zvl_with_capacity(cap: usize) -> Self`
  - `fn zvl_clear(self: & mut Self)`
  - `fn zvl_reserve(self: & mut Self, addl: usize)`
  - `fn owned_as_t(o: &<Self as >::OwnedType) -> &T`
  - `fn zvl_from_borrowed(b: &'a VarZeroSlice<T, F>) -> Self`
  - `fn zvl_as_borrowed_inner(self: &Self) -> Option<&'a VarZeroSlice<T, F>>`
  - `fn zvl_permute(self: & mut Self, permutation: & mut [usize])`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ZeroVecLike**
  - `fn zvl_new_borrowed() -> &'static <Self as >::SliceVariant`
  - `fn zvl_binary_search(self: &Self, k: &T) -> Result<usize, usize>`
  - `fn zvl_binary_search_in_range(self: &Self, k: &T, range: Range<usize>) -> Option<Result<usize, usize>>`
  - `fn zvl_binary_search_by<impl FnMut(&T) -> Ordering>(self: &Self, predicate: impl Trait) -> Result<usize, usize>`
  - `fn zvl_binary_search_in_range_by<impl FnMut(&T) -> Ordering>(self: &Self, predicate: impl Trait, range: Range<usize>) -> Option<Result<usize, usize>>`
  - `fn zvl_get(self: &Self, index: usize) -> Option<&T>`
  - `fn zvl_len(self: &Self) -> usize`
  - `fn zvl_as_borrowed(self: &Self) -> &VarZeroSlice<T, F>`
  - `fn zvl_get_as_t<R, impl FnOnce(&T) -> R>(g: &<Self as >::GetType, f: impl Trait) -> R`
- **From**
  - `fn from(other: &'a VarZeroSlice<T, F>) -> Self`
- **From**
  - `fn from(elements: &[A]) -> Self`
- **Yokeable**
  - `fn transform(self: &'a Self) -> &'a <Self as >::Output`
  - `fn transform_owned(self: Self) -> <Self as >::Output`
  - `fn make(from: <Self as >::Output) -> Self`
  - `fn transform_mut<F>(self: &'a  mut Self, f: F)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **ZeroFrom**
  - `fn zero_from(other: &'zf VarZeroSlice<T, F>) -> Self`



