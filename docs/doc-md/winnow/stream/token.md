**winnow > stream > token**

# Module: stream::token

## Contents

**Structs**

- [`TokenSlice`](#tokenslice) - Specialized input for parsing lexed tokens

---

## winnow::stream::token::TokenSlice

*Struct*

Specialized input for parsing lexed tokens

Helpful impls
- Any `PartialEq` type (e.g. a `TokenKind` or `&str`) can be used with
  [`literal`][crate::token::literal]
- A `PartialEq` for `&str` allows for using `&str` as a parser for tokens
- [`ContainsToken`][crate::stream::ContainsToken] for `T` to for parsing with token sets
- [`Location`] for `T` to extract spans from tokens

See also [Lexing and Parsing][crate::_topic::lexing].

**Generic Parameters:**
- 't
- T

**Methods:**

- `fn new(input: &'t [T]) -> Self` - Make a stream to parse tokens
- `fn reset_to_start(self: & mut Self)` - Reset the stream to the start
- `fn previous_tokens(self: &Self) -> impl Trait` - Iterate over consumed tokens starting with the last emitted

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
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Compare**
  - `fn compare(self: &Self, t: O) -> CompareResult`
- **Offset**
  - `fn offset_from(self: &Self, other: &Self) -> usize`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Location**
  - `fn previous_token_end(self: &Self) -> usize`
  - `fn current_token_start(self: &Self) -> usize`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **UpdateSlice**
  - `fn update_slice(self: Self, inner: <Self as >::Slice) -> Self`
- **Offset**
  - `fn offset_from(self: &Self, other: &<TokenSlice<T> as Stream>::Checkpoint) -> usize`
- **StreamIsPartial**
  - `fn complete(self: & mut Self) -> <Self as >::PartialState`
  - `fn restore_partial(self: & mut Self, state: <Self as >::PartialState)`
  - `fn is_partial_supported() -> bool`
  - `fn is_partial(self: &Self) -> bool`
- **SliceLen**
  - `fn slice_len(self: &Self) -> usize`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



