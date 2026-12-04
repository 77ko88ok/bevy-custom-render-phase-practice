**icu_collections > char16trie > trie**

# Module: char16trie::trie

## Contents

**Structs**

- [`Char16Trie`](#char16trie) - This struct represents a de-serialized `Char16Trie` that was exported from
- [`Char16TrieCursor`](#char16triecursor) - A cursor into a [`Char16Trie`], useful for stepwise lookup.
- [`Char16TrieIterator`](#char16trieiterator) - This struct represents an iterator over a [`Char16Trie`].

**Enums**

- [`TrieResult`](#trieresult) - An enum representing the return value from a lookup in [`Char16Trie`].

---

## icu_collections::char16trie::trie::Char16Trie

*Struct*

This struct represents a de-serialized `Char16Trie` that was exported from
ICU binary data.

Light-weight, non-const reader class for a `CharsTrie`. Traverses a
char-serialized data structure with minimal state, for mapping 16-bit-unit
sequences to non-negative integer values.

For more information:
- [ICU4C UCharsTrie](https://unicode-org.github.io/icu-docs/apidoc/released/icu4c/classicu_1_1UCharsTrie.html)
- [ICU4J CharsTrie](https://unicode-org.github.io/icu-docs/apidoc/released/icu4j/com/ibm/icu/util/CharsTrie.html) API.

**Generic Parameters:**
- 'data

**Methods:**

- `fn new(data: ZeroVec<'data, u16>) -> Self` - Returns a new [`Char16Trie`] with ownership of the provided data.
- `fn cursor(self: &Self) -> Char16TrieCursor` - Returns a new [`Char16TrieCursor`] backed by borrowed data from the `trie` data.
- `fn iter(self: &Self) -> Char16TrieIterator` - Returns a new [`Char16TrieIterator`] backed by borrowed data from the `trie` data

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Yokeable**
  - `fn transform(self: &'yoke Self) -> &'yoke <Self as >::Output`
  - `fn transform_owned(self: Self) -> <Self as >::Output`
  - `fn make(from: <Self as >::Output) -> Self`
  - `fn transform_mut<F>(self: &'yoke  mut Self, f: F)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **ZeroFrom**
  - `fn zero_from(this: &'zf Char16Trie<'zf_inner>) -> Self`



## icu_collections::char16trie::trie::Char16TrieCursor

*Struct*

A cursor into a [`Char16Trie`], useful for stepwise lookup.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(trie: &'a ZeroSlice<u16>) -> Self` - Returns a new [`Char16TrieCursor`] backed by borrowed data for the `trie` array.
- `fn step(self: & mut Self, c: char)` - Steps the cursor one `char` into the trie.
- `fn step32(self: & mut Self, c: u32)` - Steps the cursor one code point (up to `0x10ffff`) into the trie.
- `fn step16(self: & mut Self, c: u16)` - Steps the cursor one 16-bit code unit into the trie.
- `fn value(self: &Self) -> Option<i32>` - Returns the value at the current position.
- `fn is_empty(self: &Self) -> bool` - Checks whether the cursor points to an empty trie (i.e., no further

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Write**
  - `fn write_str(self: & mut Self, s: &str) -> core::fmt::Result`
  - `fn write_char(self: & mut Self, c: char) -> core::fmt::Result`



## icu_collections::char16trie::trie::Char16TrieIterator

*Struct*

This struct represents an iterator over a [`Char16Trie`].

**Generic Parameters:**
- 'a

**Tuple Struct**: `()`

**Methods:**

- `fn new(trie: &'a ZeroSlice<u16>) -> Self` - Returns a new [`Char16TrieIterator`] backed by borrowed data for the `trie` array
- `fn next(self: & mut Self, c: char) -> TrieResult` - Traverses the trie from the current state for this input char.
- `fn next32(self: & mut Self, c: u32) -> TrieResult` - Traverses the trie from the current state for this input char.
- `fn next16(self: & mut Self, c: u16) -> TrieResult` - Traverses the trie from the current state for this input char.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## icu_collections::char16trie::trie::TrieResult

*Enum*

An enum representing the return value from a lookup in [`Char16Trie`].

**Variants:**
- `NoMatch` - The input unit(s) did not continue a matching string.
- `NoValue` - The input unit(s) matched a string but there is no value for the string
- `FinalValue(i32)` - The input unit(s) continued a matching string and there is a value for
- `Intermediate(i32)` - The input unit(s) continued a matching string and there is a value for

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



