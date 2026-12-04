**icu_collections > codepointinvliststringlist**

# Module: codepointinvliststringlist

## Contents

**Structs**

- [`CodePointInversionListAndStringList`](#codepointinversionlistandstringlist) - A data structure providing a concrete implementation of a set of code points and strings,
- [`CodePointInversionListAndStringListULE`](#codepointinversionlistandstringlistule) - [`VarULE`](zerovec::ule::VarULE) type for [`CodePointInversionListAndStringList`]. See [`CodePointInversionListAndStringList`] for documentation.

**Enums**

- [`InvalidStringList`](#invalidstringlist) - Custom Errors for [`CodePointInversionListAndStringList`].

---

## icu_collections::codepointinvliststringlist::CodePointInversionListAndStringList

*Struct*

A data structure providing a concrete implementation of a set of code points and strings,
using an inversion list for the code points.

This is what ICU4C calls a `UnicodeSet`.

**Generic Parameters:**
- 'data

**Methods:**

- `fn try_from(cp_inv_list: CodePointInversionList<'data>, str_list: VarZeroVec<'data, str>) -> Result<Self, InvalidStringList>` - Returns a new [`CodePointInversionListAndStringList`] from both a [`CodePointInversionList`] for the
- `fn size(self: &Self) -> usize` - Returns the number of elements in this set (its cardinality).
- `fn has_strings(self: &Self) -> bool` - Return true if this set contains multi-code point strings or the empty string.
- `fn contains_str(self: &Self, s: &str) -> bool`
- `fn contains_utf8(self: &Self, s: &[u8]) -> bool` - See [`Self::contains_str`]
- `fn contains32(self: &Self, cp: u32) -> bool`
- `fn contains(self: &Self, ch: char) -> bool`
- `fn code_points(self: &Self) -> &CodePointInversionList<'data>` - Access the underlying [`CodePointInversionList`].
- `fn strings(self: &Self) -> &VarZeroSlice<str>` - Access the contained strings.

**Traits:** Eq

**Trait Implementations:**

- **EncodeAsVarULE**
  - `fn encode_var_ule_as_slices<R, impl FnOnce(&[&[u8]]) -> R>(self: &Self, cb: impl Trait) -> R`
  - `fn encode_var_ule_len(self: &Self) -> usize`
  - `fn encode_var_ule_write(self: &Self, dst: & mut [u8])`
- **ZeroFrom**
  - `fn zero_from(this: &'zf CodePointInversionListAndStringList<'zf_inner>) -> Self`
- **Yokeable**
  - `fn transform(self: &'yoke Self) -> &'yoke <Self as >::Output`
  - `fn transform_owned(self: Self) -> <Self as >::Output`
  - `fn make(from: <Self as >::Output) -> Self`
  - `fn transform_mut<F>(self: &'yoke  mut Self, f: F)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(other: &'data CodePointInversionListAndStringListULE) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **ZeroFrom**
  - `fn zero_from(other: &'data CodePointInversionListAndStringListULE) -> Self`



## icu_collections::codepointinvliststringlist::CodePointInversionListAndStringListULE

*Struct*

[`VarULE`](zerovec::ule::VarULE) type for [`CodePointInversionListAndStringList`]. See [`CodePointInversionListAndStringList`] for documentation.

**Methods:**

- `fn cp_inv_list<'a>(self: &'a Self) -> &'a CodePointInversionListULE` - Access the VarULE type behind the unsized `cp_inv_list` field
- `fn str_list<'a>(self: &'a Self) -> &'a zerovec::VarZeroSlice<str>` - Access the VarULE type behind the unsized `str_list` field

**Traits:** Eq

**Trait Implementations:**

- **VarULE**
  - `fn validate_bytes(bytes_one: &[u8]) -> Result<(), zerovec::ule::UleError>`
  - `fn from_bytes_unchecked(bytes: &[u8]) -> &Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## icu_collections::codepointinvliststringlist::InvalidStringList

*Enum*

Custom Errors for [`CodePointInversionListAndStringList`].

**Variants:**
- `InvalidStringLength()` - A string in the string list had an invalid length
- `StringListNotUnique()` - A string in the string list appears more than once
- `StringListNotSorted()` - Two strings in the string list compare to each other opposite of sorted order

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



