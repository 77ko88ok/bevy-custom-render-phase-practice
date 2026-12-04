**utf8_iter > basic**

# Module: basic

## Contents

**Structs**

- [`DefaultHandler`](#defaulthandler) - The basic `Output = char` case.
- [`Utf8CharIndices`](#utf8charindices) - Iterator by `char` and their indices over `&[u8]` that contains
- [`Utf8Chars`](#utf8chars) - Iterator by `char` over `&[u8]` that contains

**Traits**

- [`Utf8CharsEx`](#utf8charsex) - Convenience trait that adds `chars()` and `char_indices()` methods

---

## utf8_iter::basic::DefaultHandler

*Struct*

The basic `Output = char` case.

(Normally this is not particularly interesting outside the
crate, but exporting this is useful for testing.)

**Unit Struct**

**Methods:**

- `fn new() -> Self` - Constructs a new `DefaultHandler`

**Trait Implementations:**

- **Utf8Handler**
  - `fn single_byte(self: &Self, ascii: Ascii) -> <Self as >::Output` - Map a single-byte UTF-8 sequence to `Output`.
  - `fn two_byte(self: &Self, sequence: TwoByteSequence) -> <Self as >::Output` - Map a two-byte UTF-8 sequence to `Output`.
  - `fn three_byte(self: &Self, sequence: ThreeByteSequence) -> <Self as >::Output` - Map a three-byte UTF-8 sequence to `Output`.
  - `fn four_byte(self: &Self, sequence: FourByteSequence) -> <Self as >::Output` - Map a four-byte UTF-8 sequence to `Output`.
  - `fn error(self: &Self) -> <Self as >::Output` - Map a single UTF-8 error to `Output`.
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## utf8_iter::basic::Utf8CharIndices

*Struct*

Iterator by `char` and their indices over `&[u8]` that contains
potentially-invalid UTF-8. See the crate documentation.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(bytes: &'a [u8]) -> Self` - Creates the iterator from a byte slice.
- `fn as_slice(self: &Self) -> &'a [u8]` - Views the current remaining data in the iterator as a subslice
- `fn offset(self: &Self) -> usize` - The current index offset

**Traits:** FusedIterator

**Trait Implementations:**

- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn count(self: Self) -> usize`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## utf8_iter::basic::Utf8Chars

*Struct*

Iterator by `char` over `&[u8]` that contains
potentially-invalid UTF-8. See the crate documentation.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(bytes: &'a [u8]) -> Self` - Creates the iterator from a byte slice.
- `fn as_slice(self: &Self) -> &'a [u8]` - Views the current remaining data in the iterator as a subslice

**Traits:** FusedIterator

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn count(self: Self) -> usize`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## utf8_iter::basic::Utf8CharsEx

*Trait*

Convenience trait that adds `chars()` and `char_indices()` methods
similar to the ones on string slices to byte slices.

**Methods:**

- `chars`: Iterator over `char`s
- `char_indices`: Iterator over `char`s and their indices



