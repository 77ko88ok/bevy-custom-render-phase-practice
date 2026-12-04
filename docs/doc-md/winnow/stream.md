**winnow > stream**

# Module: stream

## Contents

**Structs**

- [`Checkpoint`](#checkpoint) - Ensure checkpoint details are kept private

**Enums**

- [`CompareResult`](#compareresult) - Result of [`Compare::compare`]
- [`Needed`](#needed) - Contains information on needed data if a parser returned `Incomplete`

**Traits**

- [`Accumulate`](#accumulate) - Abstracts something which can extend an `Extend`.
- [`AsBStr`](#asbstr) - Helper trait for types that can be viewed as a byte slice
- [`AsBytes`](#asbytes) - Helper trait for types that can be viewed as a byte slice
- [`AsChar`](#aschar) - Transforms a token into a char for basic string parsing
- [`Compare`](#compare) - Abstracts comparison operations
- [`ContainsToken`](#containstoken) - Check if a token is in a set of possible tokens
- [`FindSlice`](#findslice) - Look for a slice in self
- [`Location`](#location) - Current parse locations offset
- [`Offset`](#offset) - Useful functions to calculate the offset between slices and show a hexdump of a slice
- [`ParseSlice`](#parseslice) - Used to integrate `str`'s `parse()` method
- [`SliceLen`](#slicelen) - Abstract method to calculate the input length
- [`Stream`](#stream) - Core definition for parser input state
- [`StreamIsPartial`](#streamispartial) - Marks the input as being the complete buffer or a partial buffer for streaming input
- [`ToUsize`](#tousize) - Helper trait to convert numbers to usize.
- [`UpdateSlice`](#updateslice) - Convert a `Stream` into an appropriate `Output` type

**Type Aliases**

- [`Str`](#str) - UTF-8 Stream

---

## winnow::stream::Accumulate

*Trait*

Abstracts something which can extend an `Extend`.

Used to build modified input slices in [`escaped`][crate::ascii::escaped].

**Methods:**

- `initial`: Create a new `Extend` of the correct type
- `accumulate`: Accumulate the input into an accumulator



## winnow::stream::AsBStr

*Trait*

Helper trait for types that can be viewed as a byte slice

**Methods:**

- `as_bstr`: Casts the input type to a byte slice



## winnow::stream::AsBytes

*Trait*

Helper trait for types that can be viewed as a byte slice

**Methods:**

- `as_bytes`: Casts the input type to a byte slice



## winnow::stream::AsChar

*Trait*

Transforms a token into a char for basic string parsing

**Methods:**

- `as_char`: Makes a char from self
- `is_alpha`: Tests that self is an ASCII alphabetic character
- `is_alphanum`: Tests that self is an alphabetic character
- `is_dec_digit`: Tests that self is a decimal digit
- `is_hex_digit`: Tests that self is an hex digit
- `is_oct_digit`: Tests that self is an octal digit
- `len`: Gets the len in bytes for self
- `is_space`: Tests that self is ASCII space or tab
- `is_newline`: Tests if byte is ASCII newline: \n



## winnow::stream::Checkpoint

*Struct*

Ensure checkpoint details are kept private

**Generic Parameters:**
- T
- S

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Offset**
  - `fn offset_from(self: &Self, start: &Self) -> usize`



## winnow::stream::Compare

*Trait*

Abstracts comparison operations

**Methods:**

- `compare`: Compares self to another value for equality



## winnow::stream::CompareResult

*Enum*

Result of [`Compare::compare`]

**Variants:**
- `Ok(usize)` - Comparison was successful
- `Incomplete` - We need more data to be sure
- `Error` - Comparison failed

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## winnow::stream::ContainsToken

*Trait*

Check if a token is in a set of possible tokens

While this can be implemented manually, you can also build up sets using:
- `b'c'` and `'c'`
- `b""`
- `|c| true`
- `b'a'..=b'z'`, `'a'..='z'` (etc for each [range type][std::ops])
- `(set1, set2, ...)`

# Example

For example, you could implement `hex_digit0` as:
```
# #[cfg(feature = "parser")] {
# use winnow::prelude::*;
# use winnow::{error::ErrMode, error::ContextError};
# use winnow::token::take_while;
fn hex_digit1<'s>(input: &mut &'s str) -> ModalResult<&'s str, ContextError> {
    take_while(1.., ('a'..='f', 'A'..='F', '0'..='9')).parse_next(input)
}

assert_eq!(hex_digit1.parse_peek("21cZ"), Ok(("Z", "21c")));
assert!(hex_digit1.parse_peek("H2").is_err());
assert!(hex_digit1.parse_peek("").is_err());
# }
```

**Methods:**

- `contains_token`: Returns true if self contains the token



## winnow::stream::FindSlice

*Trait*

Look for a slice in self

**Methods:**

- `find_slice`: Returns the offset of the slice if it is found



## winnow::stream::Location

*Trait*

Current parse locations offset

See [`LocatingSlice`] for adding location tracking to your [`Stream`]

**Methods:**

- `previous_token_end`: Previous token's end offset
- `current_token_start`: Current token's start offset



## winnow::stream::Needed

*Enum*

Contains information on needed data if a parser returned `Incomplete`

<div class="warning">

**Note:** This is only possible for `Stream` that are [partial][`crate::stream::StreamIsPartial`],
like [`Partial`].

</div>

**Variants:**
- `Unknown` - Needs more data, but we do not know how much
- `Size(core::num::NonZeroUsize)` - Contains a lower bound on the buffer offset needed to finish parsing

**Methods:**

- `fn new(s: usize) -> Self` - Creates `Needed` instance, returns `Needed::Unknown` if the argument is zero
- `fn is_known(self: &Self) -> bool` - Indicates if we know how many bytes we need
- `fn map<F>(self: Self, f: F) -> Self` - Maps a `Needed` to `Needed` by applying a function to a contained `Size` value.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## winnow::stream::Offset

*Trait*

Useful functions to calculate the offset between slices and show a hexdump of a slice

**Methods:**

- `offset_from`: Offset between the first byte of `start` and the first byte of `self`a



## winnow::stream::ParseSlice

*Trait*

Used to integrate `str`'s `parse()` method

**Methods:**

- `parse_slice`: Succeeds if `parse()` succeeded



## winnow::stream::SliceLen

*Trait*

Abstract method to calculate the input length

**Methods:**

- `slice_len`: Calculates the input length, as indicated by its name,



## winnow::stream::Str

*Type Alias*: `&'i str`

UTF-8 Stream



## winnow::stream::Stream

*Trait*

Core definition for parser input state

**Methods:**

- `Token`: The smallest unit being parsed
- `Slice`: Sequence of `Token`s
- `IterOffsets`: Iterate with the offset from the current location
- `Checkpoint`: A parse location within the stream
- `iter_offsets`: Iterate with the offset from the current location
- `eof_offset`: Returns the offset to the end of the input
- `next_token`: Split off the next token from the input
- `peek_token`: Split off the next token from the input
- `offset_for`: Finds the offset of the next matching token
- `offset_at`: Get the offset for the number of `tokens` into the stream
- `next_slice`: Split off a slice of tokens from the input
- `next_slice_unchecked`: Split off a slice of tokens from the input
- `peek_slice`: Split off a slice of tokens from the input
- `peek_slice_unchecked`: Split off a slice of tokens from the input
- `finish`: Advance to the end of the stream
- `peek_finish`: Advance to the end of the stream
- `checkpoint`: Save the current parse location within the stream
- `reset`: Revert the stream to a prior [`Self::Checkpoint`]
- `trace`: Write out a single-line summary of the current parse location



## winnow::stream::StreamIsPartial

*Trait*

Marks the input as being the complete buffer or a partial buffer for streaming input

See [`Partial`] for marking a presumed complete buffer type as a streaming buffer.

**Methods:**

- `PartialState`: Whether the stream is currently partial or complete
- `complete`: Mark the stream is complete
- `restore_partial`: Restore the stream back to its previous state
- `is_partial_supported`: Report whether the [`Stream`] is can ever be incomplete
- `is_partial`: Report whether the [`Stream`] is currently incomplete



## winnow::stream::ToUsize

*Trait*

Helper trait to convert numbers to usize.

By default, usize implements `From<u8>` and `From<u16>` but not
`From<u32>` and `From<u64>` because that would be invalid on some
platforms. This trait implements the conversion for platforms
with 32 and 64 bits pointer platforms

**Methods:**

- `to_usize`: converts self to usize



## winnow::stream::UpdateSlice

*Trait*

Convert a `Stream` into an appropriate `Output` type

**Methods:**

- `update_slice`: Convert an `Output` type to be used as `Stream`



