**winnow > stream > locating**

# Module: stream::locating

## Contents

**Structs**

- [`LocatingSlice`](#locatingslice) - Allow collecting the span of a parsed token within a slice

---

## winnow::stream::locating::LocatingSlice

*Struct*

Allow collecting the span of a parsed token within a slice

Converting byte offsets to line or column numbers is left up to the user, as computing column
numbers requires domain knowledge (are columns byte-based, codepoint-based, or grapheme-based?)
and O(n) iteration over the input to determine codepoint and line boundaries.

[The `line-span` crate](https://docs.rs/line-span/latest/line_span/) can help with converting
byte offsets to line numbers.

See [`Parser::span`][crate::Parser::span] and [`Parser::with_span`][crate::Parser::with_span] for more details

**Generic Parameters:**
- I

**Methods:**

- `fn new(input: I) -> Self` - Wrap another Stream with span tracking
- `fn reset_to_start(self: & mut Self)` - Reset the stream to the start

**Traits:** Copy, Eq

**Trait Implementations:**

- **UpdateSlice**
  - `fn update_slice(self: Self, inner: <Self as >::Slice) -> Self`
- **Compare**
  - `fn compare(self: &Self, other: U) -> CompareResult`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **AsBytes**
  - `fn as_bytes(self: &Self) -> &[u8]`
- **Default**
  - `fn default() -> Self`
- **Offset**
  - `fn offset_from(self: &Self, other: &Self) -> usize`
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
- **AsRef**
  - `fn as_ref(self: &Self) -> &I`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Location**
  - `fn previous_token_end(self: &Self) -> usize`
  - `fn current_token_start(self: &Self) -> usize`
- **FindSlice**
  - `fn find_slice(self: &Self, substr: T) -> Option<core::ops::Range<usize>>`
- **AsBStr**
  - `fn as_bstr(self: &Self) -> &[u8]`
- **Offset**
  - `fn offset_from(self: &Self, other: &<Self as Stream>::Checkpoint) -> usize`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **StreamIsPartial**
  - `fn complete(self: & mut Self) -> <Self as >::PartialState`
  - `fn restore_partial(self: & mut Self, state: <Self as >::PartialState)`
  - `fn is_partial_supported() -> bool`
  - `fn is_partial(self: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **SliceLen**
  - `fn slice_len(self: &Self) -> usize`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



