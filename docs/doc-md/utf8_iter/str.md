**utf8_iter > str**

# Module: str

## Contents

**Structs**

- [`CharsWithHandler`](#charswithhandler) - Iterator over guaranteed-well-formed UTF-8 with `Utf8Handler`.

---

## utf8_iter::str::CharsWithHandler

*Struct*

Iterator over guaranteed-well-formed UTF-8 with `Utf8Handler`.
The `Utf8Handler::error()` is, of course, never called.

**Generic Parameters:**
- 'a
- H

**Methods:**

- `fn new(s: &'a str, handler: H) -> Self` - Creates the iterator from a `&str` and handler.
- `fn as_str(self: &Self) -> &'a str` - Views the current remaining data in the iterator as a subslice
- `fn handler(self: &Self) -> &H` - Obtains a reference to the handler.
- `fn next_with_minimum_lead(self: & mut Self, multi_byte_lead: LeadForMultiByte) -> Option<<H as >::Output>` - Obtains the output for the next UTF-8 sequence whose lead byte

**Traits:** FusedIterator

**Trait Implementations:**

- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<H as >::Output>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<H as >::Output>`
  - `fn count(self: Self) -> usize`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



