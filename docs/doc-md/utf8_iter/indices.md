**utf8_iter > indices**

# Module: indices

## Contents

**Structs**

- [`CharIndicesWithHandler`](#charindiceswithhandler) - An iterator over the [`char`]s  and their positions.
- [`Utf8CharIndicesWithHandler`](#utf8charindiceswithhandler) - An iterator over the [`char`]s  and their positions.

---

## utf8_iter::indices::CharIndicesWithHandler

*Struct*

An iterator over the [`char`]s  and their positions.

**Generic Parameters:**
- 'a
- H

**Methods:**

- `fn new(s: &'a str, handler: H) -> Self` - Creates the iterator from a `&str` and handler.
- `fn as_str(self: &Self) -> &'a str` - Views the underlying data as a subslice of the original data.
- `fn handler(self: &Self) -> &H` - Obtains a reference to the handler.
- `fn offset(self: &Self) -> usize` - Returns the byte position of the next character, or the length

**Traits:** FusedIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<(usize, <H as >::Output)>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<(usize, <H as >::Output)>`
  - `fn count(self: Self) -> usize`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn last(self: Self) -> Option<(usize, <H as >::Output)>`



## utf8_iter::indices::Utf8CharIndicesWithHandler

*Struct*

An iterator over the [`char`]s  and their positions.

**Generic Parameters:**
- 'a
- H

**Methods:**

- `fn new(bytes: &'a [u8], handler: H) -> Self` - Creates the iterator from a byte slice and handler.
- `fn as_slice(self: &Self) -> &'a [u8]` - Views the underlying data as a subslice of the original data.
- `fn handler(self: &Self) -> &H` - Obtains a reference to the handler.
- `fn offset(self: &Self) -> usize` - Returns the byte position of the next character, or the length

**Traits:** FusedIterator

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<(usize, <H as >::Output)>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<(usize, <H as >::Output)>`
  - `fn count(self: Self) -> usize`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn last(self: Self) -> Option<(usize, <H as >::Output)>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



