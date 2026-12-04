**regex_syntax > utf8**

# Module: utf8

## Contents

**Structs**

- [`Utf8Range`](#utf8range) - A single inclusive range of UTF-8 bytes.
- [`Utf8Sequences`](#utf8sequences) - An iterator over ranges of matching UTF-8 byte sequences.

**Enums**

- [`Utf8Sequence`](#utf8sequence) - Utf8Sequence represents a sequence of byte ranges.

---

## regex_syntax::utf8::Utf8Range

*Struct*

A single inclusive range of UTF-8 bytes.

**Fields:**
- `start: u8` - Start of byte range (inclusive).
- `end: u8` - End of byte range (inclusive).

**Methods:**

- `fn matches(self: &Self, b: u8) -> bool` - Returns true if and only if the given byte is in this range.

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## regex_syntax::utf8::Utf8Sequence

*Enum*

Utf8Sequence represents a sequence of byte ranges.

To match a Utf8Sequence, a candidate byte sequence must match each
successive range.

For example, if there are two ranges, `[C2-DF][80-BF]`, then the byte
sequence `\xDD\x61` would not match because `0x61 < 0x80`.

**Variants:**
- `One(Utf8Range)` - One byte range.
- `Two([Utf8Range; 2])` - Two successive byte ranges.
- `Three([Utf8Range; 3])` - Three successive byte ranges.
- `Four([Utf8Range; 4])` - Four successive byte ranges.

**Methods:**

- `fn as_slice(self: &Self) -> &[Utf8Range]` - Returns the underlying sequence of byte ranges as a slice.
- `fn len(self: &Self) -> usize` - Returns the number of byte ranges in this sequence.
- `fn reverse(self: & mut Self)` - Reverses the ranges in this sequence.
- `fn matches(self: &Self, bytes: &[u8]) -> bool` - Returns true if and only if a prefix of `bytes` matches this sequence

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## regex_syntax::utf8::Utf8Sequences

*Struct*

An iterator over ranges of matching UTF-8 byte sequences.

The iteration represents an alternation of comprehensive byte sequences
that match precisely the set of UTF-8 encoded scalar values.

A byte sequence corresponds to one of the scalar values in the range given
if and only if it completely matches exactly one of the sequences of byte
ranges produced by this iterator.

Each sequence of byte ranges matches a unique set of bytes. That is, no two
sequences will match the same bytes.

# Example

This shows how to match an arbitrary byte sequence against a range of
scalar values.

```rust
use regex_syntax::utf8::{Utf8Sequences, Utf8Sequence};

fn matches(seqs: &[Utf8Sequence], bytes: &[u8]) -> bool {
    for range in seqs {
        if range.matches(bytes) {
            return true;
        }
    }
    false
}

// Test the basic multilingual plane.
let seqs: Vec<_> = Utf8Sequences::new('\u{0}', '\u{FFFF}').collect();

// UTF-8 encoding of 'a'.
assert!(matches(&seqs, &[0x61]));
// UTF-8 encoding of '☃' (`\u{2603}`).
assert!(matches(&seqs, &[0xE2, 0x98, 0x83]));
// UTF-8 encoding of `\u{10348}` (outside the BMP).
assert!(!matches(&seqs, &[0xF0, 0x90, 0x8D, 0x88]));
// Tries to match against a UTF-8 encoding of a surrogate codepoint,
// which is invalid UTF-8, and therefore fails, despite the fact that
// the corresponding codepoint (0xD800) falls in the range given.
assert!(!matches(&seqs, &[0xED, 0xA0, 0x80]));
// And fails against plain old invalid UTF-8.
assert!(!matches(&seqs, &[0xFF, 0xFF]));
```

If this example seems circuitous, that's because it is! It's meant to be
illustrative. In practice, you could just try to decode your byte sequence
and compare it with the scalar value range directly. However, this is not
always possible (for example, in a byte based automaton).

**Methods:**

- `fn new(start: char, end: char) -> Self` - Create a new iterator over UTF-8 byte ranges for the scalar value range

**Traits:** FusedIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



