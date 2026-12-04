**utf8_iter > handler**

# Module: handler

## Contents

**Structs**

- [`Utf8CharsWithHandler`](#utf8charswithhandler) - Iterator by `char` over `&[u8]` that contains

**Traits**

- [`Utf8Handler`](#utf8handler) - Mapping from the four kinds of byte sequences or error

---

## utf8_iter::handler::Utf8CharsWithHandler

*Struct*

Iterator by `char` over `&[u8]` that contains
potentially-invalid UTF-8 with a handler for the four
kinds of byte sequences (or error). See the crate documentation.

**Generic Parameters:**
- 'a
- H

**Methods:**

- `fn new(bytes: &'a [u8], handler: H) -> Self` - Creates the iterator from a byte slice and handler.
- `fn as_slice(self: &Self) -> &'a [u8]` - Views the current remaining data in the iterator as a subslice
- `fn handler(self: &Self) -> &H` - Obtains a reference to the handler.

**Traits:** FusedIterator

**Trait Implementations:**

- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<H as >::Output>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## utf8_iter::handler::Utf8Handler

*Trait*

Mapping from the four kinds of byte sequences or error
to output.

**Methods:**

- `Output`: The per-scalar-value output type. (In the common case,
- `single_byte`: Map a single-byte UTF-8 sequence to `Output`.
- `two_byte`: Map a two-byte UTF-8 sequence to `Output`.
- `three_byte`: Map a three-byte UTF-8 sequence to `Output`.
- `four_byte`: Map a four-byte UTF-8 sequence to `Output`.
- `error`: Map a single UTF-8 error to `Output`.



