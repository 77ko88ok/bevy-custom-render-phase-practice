**icu_collections > codepointinvlist > cpinvlist**

# Module: codepointinvlist::cpinvlist

## Contents

**Structs**

- [`CodePointInversionList`](#codepointinversionlist) - A membership wrapper for [`CodePointInversionList`].
- [`CodePointInversionListULE`](#codepointinversionlistule) - [`VarULE`](zerovec::ule::VarULE) type for [`CodePointInversionList`]. See [`CodePointInversionList`] for documentation.

---

## icu_collections::codepointinvlist::cpinvlist::CodePointInversionList

*Struct*

A membership wrapper for [`CodePointInversionList`].

Provides exposure to membership functions and constructors from serialized `CodePointSet`s (sets of code points)
and predefined ranges.

**Generic Parameters:**
- 'data

**Methods:**

- `fn try_from_inversion_list(inv_list: ZeroVec<'data, PotentialCodePoint>) -> Result<Self, InvalidSetError>` - Returns a new [`CodePointInversionList`] from an [inversion list](https://en.wikipedia.org/wiki/Inversion_list)
- `fn all() -> Self` - Returns [`CodePointInversionList`] spanning entire Unicode range
- `fn bmp() -> Self` - Returns [`CodePointInversionList`] spanning BMP range
- `fn iter_chars(self: &Self) -> impl Trait` - Yields an [`Iterator`] going through the character set in the [`CodePointInversionList`]
- `fn iter_ranges(self: &Self) -> impl Trait` - Yields an [`Iterator`] returning the ranges of the code points that are
- `fn iter_ranges_complemented(self: &Self) -> impl Trait` - Yields an [`Iterator`] returning the ranges of the code points that are
- `fn get_range_count(self: &Self) -> usize` - Returns the number of ranges contained in this [`CodePointInversionList`]
- `fn get_nth_range(self: &Self, idx: usize) -> Option<RangeInclusive<u32>>` - Returns a specific range contained in this [`CodePointInversionList`] by index.
- `fn size(self: &Self) -> usize` - Returns the number of elements of the [`CodePointInversionList`]
- `fn is_empty(self: &Self) -> bool` - Returns whether or not the [`CodePointInversionList`] is empty
- `fn contains(self: &Self, query: char) -> bool` - Checks to see the query is in the [`CodePointInversionList`]
- `fn contains32(self: &Self, query: u32) -> bool` - Checks to see the unsigned int is in the [`CodePointInversionList::all()`](CodePointInversionList::all())
- `fn position(self: &Self, query: char) -> Option<usize>` - Returns the index of `query` in the [`CodePointInversionList`], or `None` if it is not contained.
- `fn position32(self: &Self, query: u32) -> Option<usize>` - Returns the index of `query` in the [`CodePointInversionList`], or `None` if it is not contained.
- `fn contains_range<impl RangeBounds<char>>(self: &Self, range: impl Trait) -> bool` - Checks to see if the range is in the [`CodePointInversionList`]
- `fn contains_set(self: &Self, set: &Self) -> bool` - Check if the calling [`CodePointInversionList`] contains all the characters of the given [`CodePointInversionList`]
- `fn span(self: &Self, span_str: &str, contained: bool) -> usize` - Returns the end of the initial substring where the characters are either contained/not contained
- `fn span_back(self: &Self, span_str: &str, contained: bool) -> usize` - Returns the start of the trailing substring (starting from end of string) where the characters are

**Traits:** Eq

**Trait Implementations:**

- **EncodeAsVarULE**
  - `fn encode_var_ule_as_slices<R, impl FnOnce(&[&[u8]]) -> R>(self: &Self, cb: impl Trait) -> R`
  - `fn encode_var_ule_len(self: &Self) -> usize`
  - `fn encode_var_ule_write(self: &Self, dst: & mut [u8])`
- **ZeroFrom**
  - `fn zero_from(this: &'zf CodePointInversionList<'zf_inner>) -> Self`
- **Yokeable**
  - `fn transform(self: &'yoke Self) -> &'yoke <Self as >::Output`
  - `fn transform_owned(self: Self) -> <Self as >::Output`
  - `fn make(from: <Self as >::Output) -> Self`
  - `fn transform_mut<F>(self: &'yoke  mut Self, f: F)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **From**
  - `fn from(other: &'data CodePointInversionListULE) -> Self`
- **ZeroFrom**
  - `fn zero_from(other: &'data CodePointInversionListULE) -> Self`



## icu_collections::codepointinvlist::cpinvlist::CodePointInversionListULE

*Struct*

[`VarULE`](zerovec::ule::VarULE) type for [`CodePointInversionList`]. See [`CodePointInversionList`] for documentation.

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **VarULE**
  - `fn validate_bytes(bytes_one: &[u8]) -> Result<(), zerovec::ule::UleError>`
  - `fn from_bytes_unchecked(bytes: &[u8]) -> &Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



