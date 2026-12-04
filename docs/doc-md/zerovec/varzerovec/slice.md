**zerovec > varzerovec > slice**

# Module: varzerovec::slice

## Contents

**Structs**

- [`VarZeroSlice`](#varzeroslice) - A zero-copy "slice", that works for unsized types, i.e. the zero-copy version of `[T]`

---

## zerovec::varzerovec::slice::VarZeroSlice

*Struct*

A zero-copy "slice", that works for unsized types, i.e. the zero-copy version of `[T]`
where `T` is not `Sized`.

This behaves similarly to [`VarZeroVec<T>`], however [`VarZeroVec<T>`] is allowed to contain
owned data and as such is ideal for deserialization since most human readable
serialization formats cannot unconditionally deserialize zero-copy.

This type can be used inside [`VarZeroVec<T>`](crate::VarZeroVec) and [`ZeroMap`](crate::ZeroMap):
This essentially allows for the construction of zero-copy types isomorphic to `Vec<Vec<T>>` by instead
using `VarZeroVec<ZeroSlice<T>>`.

The `F` type parameter is a [`VarZeroVecFormat`] (see its docs for more details), which can be used to select the
precise format of the backing buffer with various size and performance tradeoffs. It defaults to [`Index16`].

This type can be nested within itself to allow for multi-level nested `Vec`s.

# Examples

## Nested Slices

The following code constructs the conceptual zero-copy equivalent of `Vec<Vec<Vec<str>>>`

```rust
use zerovec::{VarZeroSlice, VarZeroVec};
let strings_1: Vec<&str> = vec!["foo", "bar", "baz"];
let strings_2: Vec<&str> = vec!["twelve", "seventeen", "forty two"];
let strings_3: Vec<&str> = vec!["我", "喜歡", "烏龍茶"];
let strings_4: Vec<&str> = vec!["w", "ω", "文", "𑄃"];
let strings_12 = vec![&*strings_1, &*strings_2];
let strings_34 = vec![&*strings_3, &*strings_4];
let all_strings = vec![strings_12, strings_34];

let vzv_1: VarZeroVec<str> = VarZeroVec::from(&strings_1);
let vzv_2: VarZeroVec<str> = VarZeroVec::from(&strings_2);
let vzv_3: VarZeroVec<str> = VarZeroVec::from(&strings_3);
let vzv_4: VarZeroVec<str> = VarZeroVec::from(&strings_4);
let vzv_12 = VarZeroVec::from(&[vzv_1.as_slice(), vzv_2.as_slice()]);
let vzv_34 = VarZeroVec::from(&[vzv_3.as_slice(), vzv_4.as_slice()]);
let vzv_all = VarZeroVec::from(&[vzv_12.as_slice(), vzv_34.as_slice()]);

let reconstructed: Vec<Vec<Vec<String>>> = vzv_all
    .iter()
    .map(|v: &VarZeroSlice<VarZeroSlice<str>>| {
        v.iter()
            .map(|x: &VarZeroSlice<_>| {
                x.as_varzerovec()
                    .iter()
                    .map(|s| s.to_owned())
                    .collect::<Vec<String>>()
            })
            .collect::<Vec<_>>()
    })
    .collect::<Vec<_>>();
assert_eq!(reconstructed, all_strings);

let bytes = vzv_all.as_bytes();
let vzv_from_bytes: VarZeroVec<VarZeroSlice<VarZeroSlice<str>>> =
    VarZeroVec::parse_bytes(bytes).unwrap();
assert_eq!(vzv_from_bytes, vzv_all);
```

## Iterate over Windows

Although [`VarZeroSlice`] does not itself have a `.windows` iterator like
[`core::slice::Windows`], this behavior can be easily modeled using an iterator:

```
use zerovec::VarZeroVec;

let vzv = VarZeroVec::<str>::from(&["a", "b", "c", "d"]);
# let mut pairs: Vec<(&str, &str)> = Vec::new();

let mut it = vzv.iter().peekable();
while let (Some(x), Some(y)) = (it.next(), it.peek()) {
    // Evaluate (x, y) here.
#   pairs.push((x, y));
}
# assert_eq!(pairs, &[("a", "b"), ("b", "c"), ("c", "d")]);
```

**Generic Parameters:**
- T
- F

**Methods:**

- `fn new_empty() -> &'static Self` - Construct a new empty [`VarZeroSlice`]
- `fn from_bytes_unchecked(bytes: &[u8]) -> &Self` - Uses a `&[u8]` buffer as a `VarZeroSlice<T>` without any verification.
- `fn len(self: &Self) -> usize` - Get the number of elements in this slice
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the slice contains no elements.
- `fn iter<'b>(self: &'b Self) -> VarZeroSliceIter<'b, T, F>` - Obtain an iterator over this slice's elements
- `fn get(self: &Self, idx: usize) -> Option<&T>` - Get one of this slice's elements, returning `None` if the index is out of bounds
- `fn get_unchecked(self: &Self, idx: usize) -> &T` - Get one of this slice's elements
- `fn to_vec(self: &Self) -> Vec<Box<T>>` - Obtain an owned `Vec<Box<T>>` out of this
- `fn as_bytes(self: &Self) -> &[u8]` - Get a reference to the entire encoded backing buffer of this slice
- `fn as_varzerovec<'a>(self: &'a Self) -> VarZeroVec<'a, T, F>` - Get this [`VarZeroSlice`] as a borrowed [`VarZeroVec`]
- `fn parse_bytes<'a>(slice: &'a [u8]) -> Result<&'a Self, UleError>` - Parse a [`VarZeroSlice`] from a slice of the appropriate format
- `fn binary_search(self: &Self, x: &T) -> Result<usize, usize>` - Binary searches a sorted `VarZeroVec<T>` for the given element. For more information, see
- `fn binary_search_in_range(self: &Self, x: &T, range: Range<usize>) -> Option<Result<usize, usize>>` - Binary searches a `VarZeroVec<T>` for the given element within a certain sorted range.
- `fn binary_search_by<impl FnMut(&T) -> Ordering>(self: &Self, predicate: impl Trait) -> Result<usize, usize>` - Binary searches a sorted `VarZeroVec<T>` for the given predicate. For more information, see
- `fn binary_search_in_range_by<impl FnMut(&T) -> Ordering>(self: &Self, predicate: impl Trait, range: Range<usize>) -> Option<Result<usize, usize>>` - Binary searches a `VarZeroVec<T>` for the given predicate within a certain sorted range.

**Traits:** Eq

**Trait Implementations:**

- **AsRef**
  - `fn as_ref(self: &Self) -> &VarZeroSlice<T, F>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **VarULE**
  - `fn validate_bytes(bytes: &[u8]) -> Result<(), UleError>`
  - `fn from_bytes_unchecked(bytes: &[u8]) -> &Self`
  - `fn as_bytes(self: &Self) -> &[u8]`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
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
- **PartialEq**
  - `fn eq(self: &Self, other: &VarZeroSlice<T, F>) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **Index**
  - `fn index(self: &Self, index: usize) -> &<Self as >::Output`



