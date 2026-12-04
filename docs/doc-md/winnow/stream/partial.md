**winnow > stream > partial**

# Module: stream::partial

## Contents

**Structs**

- [`Partial`](#partial) - Mark the input as a partial buffer for streaming input.

---

## winnow::stream::partial::Partial

*Struct*

Mark the input as a partial buffer for streaming input.

Complete input means that we already have all of the data. This will be the common case with
small files that can be read entirely to memory.

In contrast, streaming input assumes that we might not have all of the data.
This can happen with some network protocol or large file parsers, where the
input buffer can be full and need to be resized or refilled.
- [`ErrMode::Incomplete`][crate::error::ErrMode::Incomplete] will report how much more data is needed.
- [`Parser::complete_err`][crate::Parser::complete_err] transform
  [`ErrMode::Incomplete`][crate::error::ErrMode::Incomplete] to
  [`ErrMode::Backtrack`][crate::error::ErrMode::Backtrack]

See also [`StreamIsPartial`] to tell whether the input supports complete or partial parsing.

See also [Special Topics: Parsing Partial Input][crate::_topic::partial].

# Example

Here is how it works in practice:

```rust
# #[cfg(feature = "ascii")] {
# use winnow::{Result, error::ErrMode, error::Needed, error::ContextError, token, ascii, stream::Partial};
# use winnow::prelude::*;

fn take_partial<'s>(i: &mut Partial<&'s [u8]>) -> ModalResult<&'s [u8], ContextError> {
  token::take(4u8).parse_next(i)
}

fn take_complete<'s>(i: &mut &'s [u8]) -> ModalResult<&'s [u8], ContextError> {
  token::take(4u8).parse_next(i)
}

// both parsers will take 4 bytes as expected
assert_eq!(take_partial.parse_peek(Partial::new(&b"abcde"[..])), Ok((Partial::new(&b"e"[..]), &b"abcd"[..])));
assert_eq!(take_complete.parse_peek(&b"abcde"[..]), Ok((&b"e"[..], &b"abcd"[..])));

// if the input is smaller than 4 bytes, the partial parser
// will return `Incomplete` to indicate that we need more data
assert_eq!(take_partial.parse_peek(Partial::new(&b"abc"[..])), Err(ErrMode::Incomplete(Needed::new(1))));

// but the complete parser will return an error
assert!(take_complete.parse_peek(&b"abc"[..]).is_err());

// the alpha0 function takes 0 or more alphabetic characters
fn alpha0_partial<'s>(i: &mut Partial<&'s str>) -> ModalResult<&'s str, ContextError> {
  ascii::alpha0.parse_next(i)
}

fn alpha0_complete<'s>(i: &mut &'s str) -> ModalResult<&'s str, ContextError> {
  ascii::alpha0.parse_next(i)
}

// if there's a clear limit to the taken characters, both parsers work the same way
assert_eq!(alpha0_partial.parse_peek(Partial::new("abcd;")), Ok((Partial::new(";"), "abcd")));
assert_eq!(alpha0_complete.parse_peek("abcd;"), Ok((";", "abcd")));

// but when there's no limit, the partial version returns `Incomplete`, because it cannot
// know if more input data should be taken. The whole input could be "abcd;", or
// "abcde;"
assert_eq!(alpha0_partial.parse_peek(Partial::new("abcd")), Err(ErrMode::Incomplete(Needed::new(1))));

// while the complete version knows that all of the data is there
assert_eq!(alpha0_complete.parse_peek("abcd"), Ok(("", "abcd")));
# }
```

**Generic Parameters:**
- I

**Methods:**

- `fn new(input: I) -> Self` - Create a partial input
- `fn into_inner(self: Self) -> I` - Extract the original [`Stream`]

**Traits:** Eq, Copy

**Trait Implementations:**

- **Stream**
  - `fn iter_offsets(self: &Self) -> <Self as >::IterOffsets`
  - `fn eof_offset(self: &Self) -> usize`
  - `fn next_token(self: & mut Self) -> Option<<Self as >::Token>`
  - `fn peek_token(self: &Self) -> Option<<Self as >::Token>`
  - `fn offset_for<P>(self: &Self, predicate: P) -> Option<usize>`
  - `fn offset_at(self: &Self, tokens: usize) -> Result<usize, Needed>`
  - `fn next_slice(self: & mut Self, offset: usize) -> <Self as >::Slice`
  - `fn next_slice_unchecked(self: & mut Self, offset: usize) -> <Self as >::Slice`
  - `fn peek_slice(self: &Self, offset: usize) -> <Self as >::Slice`
  - `fn peek_slice_unchecked(self: &Self, offset: usize) -> <Self as >::Slice`
  - `fn checkpoint(self: &Self) -> <Self as >::Checkpoint`
  - `fn reset(self: & mut Self, checkpoint: &<Self as >::Checkpoint)`
  - `fn trace(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **UpdateSlice**
  - `fn update_slice(self: Self, inner: <Self as >::Slice) -> Self`
- **Compare**
  - `fn compare(self: &Self, t: T) -> CompareResult`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **AsBytes**
  - `fn as_bytes(self: &Self) -> &[u8]`
- **Offset**
  - `fn offset_from(self: &Self, start: &Self) -> usize`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Location**
  - `fn previous_token_end(self: &Self) -> usize`
  - `fn current_token_start(self: &Self) -> usize`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **FindSlice**
  - `fn find_slice(self: &Self, substr: T) -> Option<core::ops::Range<usize>>`
- **AsBStr**
  - `fn as_bstr(self: &Self) -> &[u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Offset**
  - `fn offset_from(self: &Self, other: &<Self as Stream>::Checkpoint) -> usize`
- **StreamIsPartial**
  - `fn complete(self: & mut Self) -> <Self as >::PartialState`
  - `fn restore_partial(self: & mut Self, state: <Self as >::PartialState)`
  - `fn is_partial_supported() -> bool`
  - `fn is_partial(self: &Self) -> bool`
- **SliceLen**
  - `fn slice_len(self: &Self) -> usize`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



