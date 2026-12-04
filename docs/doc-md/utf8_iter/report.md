**utf8_iter > report**

# Module: report

## Contents

**Structs**

- [`ErrorReportingUtf8CharIndices`](#errorreportingutf8charindices) - Iterator by `Result<char,Utf8CharsError>` and their indices over
- [`ErrorReportingUtf8Chars`](#errorreportingutf8chars) - Iterator by `Result<char,Utf8CharsError>` over `&[u8]` that contains
- [`Utf8CharsError`](#utf8charserror) - A type for signaling UTF-8 errors.

---

## utf8_iter::report::ErrorReportingUtf8CharIndices

*Struct*

Iterator by `Result<char,Utf8CharsError>` and their indices over
`&[u8]` that contains potentially-invalid UTF-8. See the crate
documentation.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(bytes: &'a [u8]) -> Self` - Creates the iterator from a byte slice.
- `fn as_slice(self: &Self) -> &'a [u8]` - Views the current remaining data in the iterator as a subslice
- `fn offset(self: &Self) -> usize` - The current index offset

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



## utf8_iter::report::ErrorReportingUtf8Chars

*Struct*

Iterator by `Result<char,Utf8CharsError>` over `&[u8]` that contains
potentially-invalid UTF-8. There is exactly one `Utf8CharsError` per
each error as defined by the WHATWG Encoding Standard.

```
let s = b"a\xFFb\xFF\x80c\xF0\x9F\xA4\xA6\xF0\x9F\xA4\xF0\x9F\xF0d";
let plain = utf8_iter::Utf8Chars::new(s);
let reporting = utf8_iter::ErrorReportingUtf8Chars::new(s);
assert!(plain.eq(reporting.map(|r| r.unwrap_or('\u{FFFD}'))));
```

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(bytes: &'a [u8]) -> Self` - Creates the iterator from a byte slice.
- `fn as_slice(self: &Self) -> &'a [u8]` - Views the current remaining data in the iterator as a subslice

**Traits:** FusedIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn count(self: Self) -> usize`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn last(self: Self) -> Option<<Self as >::Item>`



## utf8_iter::report::Utf8CharsError

*Struct*

A type for signaling UTF-8 errors.

**Unit Struct**

**Traits:** Error, Eq, Copy

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> Result<(), core::fmt::Error>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



