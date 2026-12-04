**icu_collections > codepointtrie > cptrie**

# Module: codepointtrie::cptrie

## Contents

**Structs**

- [`CodePointMapRange`](#codepointmaprange) - Represents a range of consecutive code points sharing the same value in a
- [`CodePointMapRangeIterator`](#codepointmaprangeiterator) - A custom [`Iterator`] type specifically for a code point trie that returns
- [`CodePointTrie`](#codepointtrie) - This struct represents a de-serialized [`CodePointTrie`] that was exported from
- [`CodePointTrieHeader`](#codepointtrieheader) - This struct contains the fixed-length header fields of a [`CodePointTrie`].
- [`FastCodePointTrie`](#fastcodepointtrie) - Type-safe wrapper for a fast trie guaranteeing
- [`SmallCodePointTrie`](#smallcodepointtrie) - Type-safe wrapper for a small trie guaranteeing
- [`TypedCodePointTrieError`](#typedcodepointtrieerror) - Error indicating that the `TrieType` of an untyped trie

**Enums**

- [`TrieType`](#trietype) - The type of trie represents whether the trie has an optimization that
- [`Typed`](#typed) - Holder for either fast or small trie with the trie

**Traits**

- [`TrieValue`](#trievalue) - A trait representing the values stored in the data array of a [`CodePointTrie`].
- [`TypedCodePointTrie`](#typedcodepointtrie) - Trait for writing trait bounds for monomorphizing over either

---

## icu_collections::codepointtrie::cptrie::CodePointMapRange

*Struct*

Represents a range of consecutive code points sharing the same value in a
code point map.

The start and end of the interval is represented as a
`RangeInclusive<u32>`, and the value is represented as `T`.

**Generic Parameters:**
- T

**Fields:**
- `range: core::ops::RangeInclusive<u32>` - Range of code points from start to end (inclusive).
- `value: T` - Trie value associated with this range.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## icu_collections::codepointtrie::cptrie::CodePointMapRangeIterator

*Struct*

A custom [`Iterator`] type specifically for a code point trie that returns
[`CodePointMapRange`]s.

**Generic Parameters:**
- 'a
- T

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## icu_collections::codepointtrie::cptrie::CodePointTrie

*Struct*

This struct represents a de-serialized [`CodePointTrie`] that was exported from
ICU binary data.

For more information:
- [ICU Site design doc](https://unicode-org.github.io/icu/design/struct/utrie)
- [ICU User Guide section on Properties lookup](https://unicode-org.github.io/icu/userguide/strings/properties.html#lookup)

**Generic Parameters:**
- 'trie
- T

**Methods:**

- `fn get32_u32(self: &Self, code_point: u32) -> u32` - Returns the value that is associated with `code_point` for this [`CodePointTrie`]
- `fn try_new(header: CodePointTrieHeader, index: ZeroVec<'trie, u16>, data: ZeroVec<'trie, T>) -> Result<CodePointTrie<'trie, T>, Error>` - Returns a new [`CodePointTrie`] backed by borrowed data for the `index`
- `fn to_typed(self: Self) -> Typed<FastCodePointTrie<'trie, T>, SmallCodePointTrie<'trie, T>>` - Turns this trie into a version whose trie type is encoded in the Rust type.
- `fn as_typed_ref(self: &Self) -> Typed<&FastCodePointTrie<'trie, T>, &SmallCodePointTrie<'trie, T>>` - Obtains a reference to this trie as a Rust type that encodes the trie type in the Rust type.
- `fn get32(self: &Self, code_point: u32) -> T` - Returns the value that is associated with `code_point` in this [`CodePointTrie`].
- `fn get(self: &Self, c: char) -> T` - Returns the value that is associated with `char` in this [`CodePointTrie`].
- `fn get16(self: &Self, bmp: u16) -> T` - Returns the value that is associated with `bmp` in this [`CodePointTrie`].
- `fn get32_supplementary(self: &Self, supplementary: u32) -> T` - Lookup trie value by non-Basic Multilingual Plane Scalar Value.
- `fn get32_ule(self: &Self, code_point: u32) -> Option<&<T as >::ULE>` - Returns a reference to the ULE of the value that is associated with `code_point` in this [`CodePointTrie`].
- `fn get_range(self: &Self, start: u32) -> Option<CodePointMapRange<T>>` - Returns a [`CodePointMapRange`] struct which represents a range of code
- `fn iter_ranges(self: &Self) -> CodePointMapRangeIterator<T>` - Yields an [`Iterator`] returning ranges of consecutive code points that
- `fn iter_ranges_for_value(self: &Self, value: T) -> impl Trait` - Yields an [`Iterator`] returning the ranges of the code points whose values
- `fn iter_ranges_mapped<'a, U, impl FnMut(T) -> U + Copy + 'a>(self: &'a Self, map: impl Trait) -> impl Trait` - Yields an [`Iterator`] returning the ranges of the code points after passing
- `fn error_value(self: &Self) -> T` - Returns the value used as an error value for this trie
- `fn null_value(self: &Self) -> T` - Returns the value used as a null value for this trie

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ZeroFrom**
  - `fn zero_from(this: &'zf CodePointTrie<'zf_inner, T>) -> Self`
- **Yokeable**
  - `fn transform(self: &'yoke Self) -> &'yoke <Self as >::Output`
  - `fn transform_owned(self: Self) -> <Self as >::Output`
  - `fn make(from: <Self as >::Output) -> Self`
  - `fn transform_mut<F>(self: &'yoke  mut Self, f: F)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## icu_collections::codepointtrie::cptrie::CodePointTrieHeader

*Struct*

This struct contains the fixed-length header fields of a [`CodePointTrie`].

# Safety Invariant

The `trie_type` field must not change after construction.

(In practice, all the fields here remain unchanged during the lifetime
of the trie.)

**Fields:**
- `high_start: u32` - The code point of the start of the last range of the trie. A
- `shifted12_high_start: u16` - A version of the `high_start` value that is right-shifted 12 spaces,
- `index3_null_offset: u16` - Offset for the null block in the "index-3" table of the `index` array.
- `data_null_offset: u32` - Internal data null block offset, not shifted.
- `null_value: u32` - The value stored in the trie that represents a null value being
- `trie_type: TrieType` - The enum value representing the type of trie, where trie type is as it

**Traits:** Copy, Eq

**Trait Implementations:**

- **ZeroFrom**
  - `fn zero_from(this: &'zf Self) -> Self`
- **Yokeable**
  - `fn transform(self: &Self) -> &<Self as >::Output`
  - `fn transform_owned(self: Self) -> <Self as >::Output`
  - `fn make(this: <Self as >::Output) -> Self`
  - `fn transform_mut<F>(self: &'yoke  mut Self, f: F)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## icu_collections::codepointtrie::cptrie::FastCodePointTrie

*Struct*

Type-safe wrapper for a fast trie guaranteeing
the the getters don't branch on the trie type
and for guarenteeing that `get16` is branchless
in release builds.

**Generic Parameters:**
- 'trie
- T

**Trait Implementations:**

- **TryFrom**
  - `fn try_from(value: CodePointTrie<'trie, T>) -> Result<FastCodePointTrie<'trie, T>, TypedCodePointTrieError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **TypedCodePointTrie**
  - `fn as_untyped_ref(self: &Self) -> &CodePointTrie<'trie, T>` - Returns a reference to the wrapped `CodePointTrie`.
  - `fn to_untyped(self: Self) -> CodePointTrie<'trie, T>` - Extracts the wrapped `CodePointTrie`.
  - `fn get16(self: &Self, bmp: u16) -> T` - Lookup trie value by Basic Multilingual Plane Code Point without branching on trie type.



## icu_collections::codepointtrie::cptrie::SmallCodePointTrie

*Struct*

Type-safe wrapper for a small trie guaranteeing
the the getters don't branch on the trie type.

**Generic Parameters:**
- 'trie
- T

**Trait Implementations:**

- **TypedCodePointTrie**
  - `fn as_untyped_ref(self: &Self) -> &CodePointTrie<'trie, T>` - Returns a reference to the wrapped `CodePointTrie`.
  - `fn to_untyped(self: Self) -> CodePointTrie<'trie, T>` - Extracts the wrapped `CodePointTrie`.
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **TryFrom**
  - `fn try_from(value: CodePointTrie<'trie, T>) -> Result<SmallCodePointTrie<'trie, T>, TypedCodePointTrieError>`



## icu_collections::codepointtrie::cptrie::TrieType

*Enum*

The type of trie represents whether the trie has an optimization that
would make it smaller or faster.

Regarding performance, a trie being a small or fast type affects the number of array lookups
needed for code points in the range `[0x1000, 0x10000)`. In this range, `Small` tries use 4 array lookups,
while `Fast` tries use 2 array lookups.
Code points before the interval (in `[0, 0x1000)`) will always use 2 array lookups.
Code points after the interval (in `[0x10000, 0x10FFFF]`) will always use 4 array lookups.

Regarding size, `Fast` type tries are larger than `Small` type tries because the minimum size of
the index array is larger. The minimum size is the "fast max" limit, which is the limit of the range
of code points with 2 array lookups.

See the document [Unicode Properties and Code Point Tries in ICU4X](https://github.com/unicode-org/icu4x/blob/main/documents/design/properties_code_point_trie.md).

Also see [`UCPTrieType`](https://unicode-org.github.io/icu-docs/apidoc/dev/icu4c/ucptrie_8h.html) in ICU4C.

**Variants:**
- `Fast` - Represents the "fast" type code point tries for the
- `Small` - Represents the "small" type code point tries for the

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **TryFrom**
  - `fn try_from(trie_type_int: u8) -> Result<TrieType, Error>`



## icu_collections::codepointtrie::cptrie::TrieValue

*Trait*

A trait representing the values stored in the data array of a [`CodePointTrie`].
This trait is used as a type parameter in constructing a `CodePointTrie`.

This trait can be implemented on anything that can be represented as a u32s worth of data.

**Methods:**

- `TryFromU32Error`: Last-resort fallback value to return if we cannot read data from the trie.
- `try_from_u32`: A parsing function that is primarily motivated by deserialization contexts.
- `to_u32`: A method for converting back to a `u32` that can roundtrip through



## icu_collections::codepointtrie::cptrie::Typed

*Enum*

Holder for either fast or small trie with the trie
type encoded into the Rust type.

**Generic Parameters:**
- F
- S

**Variants:**
- `Fast(F)` - The trie type is fast.
- `Small(S)` - The trie type is small.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_collections::codepointtrie::cptrie::TypedCodePointTrie

*Trait*

Trait for writing trait bounds for monomorphizing over either
`FastCodePointTrie` or `SmallCodePointTrie`.

**Methods:**

- `TRIE_TYPE`: The `TrieType` associated with this `TypedCodePointTrie`
- `get32_u32`: Lookup trie value as `u32` by Unicode Scalar Value without branching on trie type.
- `get16`: Lookup trie value by Basic Multilingual Plane Code Point without branching on trie type.
- `get32_supplementary`: Lookup trie value by non-Basic Multilingual Plane Scalar Value without branching on trie type.
- `get`: Lookup trie value by Unicode Scalar Value without branching on trie type.
- `get32`: Lookup trie value by Unicode Code Point without branching on trie type.
- `get32_by_fast_index`: Returns the value that is associated with `code_point` in this [`CodePointTrie`]
- `as_untyped_ref`: Returns a reference to the wrapped `CodePointTrie`.
- `to_untyped`: Extracts the wrapped `CodePointTrie`.



## icu_collections::codepointtrie::cptrie::TypedCodePointTrieError

*Struct*

Error indicating that the `TrieType` of an untyped trie
does not match the requested typed trie type.

**Unit Struct**



