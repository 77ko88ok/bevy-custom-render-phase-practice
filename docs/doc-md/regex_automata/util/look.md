**regex_automata > util > look**

# Module: util::look

## Contents

**Structs**

- [`LookMatcher`](#lookmatcher) - A matcher for look-around assertions.
- [`LookSet`](#lookset) - LookSet is a memory-efficient set of look-around assertions.
- [`LookSetIter`](#looksetiter) - An iterator over all look-around assertions in a [`LookSet`].
- [`UnicodeWordBoundaryError`](#unicodewordboundaryerror) - An error that occurs when the Unicode-aware `\w` class is unavailable.

**Enums**

- [`Look`](#look) - A look-around assertion.

---

## regex_automata::util::look::Look

*Enum*

A look-around assertion.

An assertion matches at a position between characters in a haystack.
Namely, it does not actually "consume" any input as most parts of a regular
expression do. Assertions are a way of stating that some property must be
true at a particular point during matching.

For example, `(?m)^[a-z]+$` is a pattern that:

* Scans the haystack for a position at which `(?m:^)` is satisfied. That
occurs at either the beginning of the haystack, or immediately following
a `\n` character.
* Looks for one or more occurrences of `[a-z]`.
* Once `[a-z]+` has matched as much as it can, an overall match is only
reported when `[a-z]+` stops just before a `\n`.

So in this case, `abc` and `\nabc\n` match, but `\nabc1\n` does not.

Assertions are also called "look-around," "look-behind" and "look-ahead."
Specifically, some assertions are look-behind (like `^`), other assertions
are look-ahead (like `$`) and yet other assertions are both look-ahead and
look-behind (like `\b`).

# Assertions in an NFA

An assertion in a [`thompson::NFA`](crate::nfa::thompson::NFA) can be
thought of as a conditional epsilon transition. That is, a matching engine
like the [`PikeVM`](crate::nfa::thompson::pikevm::PikeVM) only permits
moving through conditional epsilon transitions when their condition
is satisfied at whatever position the `PikeVM` is currently at in the
haystack.

How assertions are handled in a `DFA` is trickier, since a DFA does not
have epsilon transitions at all. In this case, they are compiled into the
automaton itself, at the expense of more states than what would be required
without an assertion.

**Variants:**
- `Start` - Match the beginning of text. Specifically, this matches at the starting
- `End` - Match the end of text. Specifically, this matches at the ending
- `StartLF` - Match the beginning of a line or the beginning of text. Specifically,
- `EndLF` - Match the end of a line or the end of text. Specifically, this matches
- `StartCRLF` - Match the beginning of a line or the beginning of text. Specifically,
- `EndCRLF` - Match the end of a line or the end of text. Specifically, this matches
- `WordAscii` - Match an ASCII-only word boundary. That is, this matches a position
- `WordAsciiNegate` - Match an ASCII-only negation of a word boundary.
- `WordUnicode` - Match a Unicode-aware word boundary. That is, this matches a position
- `WordUnicodeNegate` - Match a Unicode-aware negation of a word boundary.
- `WordStartAscii` - Match the start of an ASCII-only word boundary. That is, this matches a
- `WordEndAscii` - Match the end of an ASCII-only word boundary. That is, this matches
- `WordStartUnicode` - Match the start of a Unicode word boundary. That is, this matches a
- `WordEndUnicode` - Match the end of a Unicode word boundary. That is, this matches a
- `WordStartHalfAscii` - Match the start half of an ASCII-only word boundary. That is, this
- `WordEndHalfAscii` - Match the end half of an ASCII-only word boundary. That is, this
- `WordStartHalfUnicode` - Match the start half of a Unicode word boundary. That is, this matches
- `WordEndHalfUnicode` - Match the end half of a Unicode word boundary. That is, this matches

**Methods:**

- `fn reversed(self: Self) -> Look` - Flip the look-around assertion to its equivalent for reverse searches.
- `fn as_repr(self: Self) -> u32` - Return the underlying representation of this look-around enumeration
- `fn from_repr(repr: u32) -> Option<Look>` - Given the underlying representation of a `Look` value, return the
- `fn as_char(self: Self) -> char` - Returns a convenient single codepoint representation of this

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_automata::util::look::LookMatcher

*Struct*

A matcher for look-around assertions.

This matcher permits configuring aspects of how look-around assertions are
matched.

# Example

A `LookMatcher` can change the line terminator used for matching multi-line
anchors such as `(?m:^)` and `(?m:$)`.

```
use regex_automata::{
    nfa::thompson::{self, pikevm::PikeVM},
    util::look::LookMatcher,
    Match, Input,
};

let mut lookm = LookMatcher::new();
lookm.set_line_terminator(b'\x00');

let re = PikeVM::builder()
    .thompson(thompson::Config::new().look_matcher(lookm))
    .build(r"(?m)^[a-z]+$")?;
let mut cache = re.create_cache();

// Multi-line assertions now use NUL as a terminator.
assert_eq!(
    Some(Match::must(0, 1..4)),
    re.find(&mut cache, b"\x00abc\x00"),
);
// ... and \n is no longer recognized as a terminator.
assert_eq!(
    None,
    re.find(&mut cache, b"\nabc\n"),
);

# Ok::<(), Box<dyn std::error::Error>>(())
```

**Methods:**

- `fn new() -> LookMatcher` - Creates a new default matcher for look-around assertions.
- `fn set_line_terminator(self: & mut Self, byte: u8) -> & mut LookMatcher` - Sets the line terminator for use with `(?m:^)` and `(?m:$)`.
- `fn get_line_terminator(self: &Self) -> u8` - Returns the line terminator that was configured for this matcher.
- `fn matches(self: &Self, look: Look, haystack: &[u8], at: usize) -> bool` - Returns true when the position `at` in `haystack` satisfies the given
- `fn matches_set(self: &Self, set: LookSet, haystack: &[u8], at: usize) -> bool` - Returns true when _all_ of the assertions in the given set match at the
- `fn is_start(self: &Self, _haystack: &[u8], at: usize) -> bool` - Returns true when [`Look::Start`] is satisfied `at` the given position
- `fn is_end(self: &Self, haystack: &[u8], at: usize) -> bool` - Returns true when [`Look::End`] is satisfied `at` the given position in
- `fn is_start_lf(self: &Self, haystack: &[u8], at: usize) -> bool` - Returns true when [`Look::StartLF`] is satisfied `at` the given
- `fn is_end_lf(self: &Self, haystack: &[u8], at: usize) -> bool` - Returns true when [`Look::EndLF`] is satisfied `at` the given position
- `fn is_start_crlf(self: &Self, haystack: &[u8], at: usize) -> bool` - Returns true when [`Look::StartCRLF`] is satisfied `at` the given
- `fn is_end_crlf(self: &Self, haystack: &[u8], at: usize) -> bool` - Returns true when [`Look::EndCRLF`] is satisfied `at` the given
- `fn is_word_ascii(self: &Self, haystack: &[u8], at: usize) -> bool` - Returns true when [`Look::WordAscii`] is satisfied `at` the given
- `fn is_word_ascii_negate(self: &Self, haystack: &[u8], at: usize) -> bool` - Returns true when [`Look::WordAsciiNegate`] is satisfied `at` the given
- `fn is_word_unicode(self: &Self, haystack: &[u8], at: usize) -> Result<bool, UnicodeWordBoundaryError>` - Returns true when [`Look::WordUnicode`] is satisfied `at` the given
- `fn is_word_unicode_negate(self: &Self, haystack: &[u8], at: usize) -> Result<bool, UnicodeWordBoundaryError>` - Returns true when [`Look::WordUnicodeNegate`] is satisfied `at` the
- `fn is_word_start_ascii(self: &Self, haystack: &[u8], at: usize) -> bool` - Returns true when [`Look::WordStartAscii`] is satisfied `at` the given
- `fn is_word_end_ascii(self: &Self, haystack: &[u8], at: usize) -> bool` - Returns true when [`Look::WordEndAscii`] is satisfied `at` the given
- `fn is_word_start_unicode(self: &Self, haystack: &[u8], at: usize) -> Result<bool, UnicodeWordBoundaryError>` - Returns true when [`Look::WordStartUnicode`] is satisfied `at` the
- `fn is_word_end_unicode(self: &Self, haystack: &[u8], at: usize) -> Result<bool, UnicodeWordBoundaryError>` - Returns true when [`Look::WordEndUnicode`] is satisfied `at` the
- `fn is_word_start_half_ascii(self: &Self, haystack: &[u8], at: usize) -> bool` - Returns true when [`Look::WordStartHalfAscii`] is satisfied `at` the
- `fn is_word_end_half_ascii(self: &Self, haystack: &[u8], at: usize) -> bool` - Returns true when [`Look::WordEndHalfAscii`] is satisfied `at` the
- `fn is_word_start_half_unicode(self: &Self, haystack: &[u8], at: usize) -> Result<bool, UnicodeWordBoundaryError>` - Returns true when [`Look::WordStartHalfUnicode`] is satisfied `at` the
- `fn is_word_end_half_unicode(self: &Self, haystack: &[u8], at: usize) -> Result<bool, UnicodeWordBoundaryError>` - Returns true when [`Look::WordEndHalfUnicode`] is satisfied `at` the

**Trait Implementations:**

- **Default**
  - `fn default() -> LookMatcher`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## regex_automata::util::look::LookSet

*Struct*

LookSet is a memory-efficient set of look-around assertions.

This is useful for efficiently tracking look-around assertions. For
example, a [`thompson::NFA`](crate::nfa::thompson::NFA) provides properties
that return `LookSet`s.

**Fields:**
- `bits: u32` - The underlying representation this set is exposed to make it possible

**Methods:**

- `fn empty() -> LookSet` - Create an empty set of look-around assertions.
- `fn full() -> LookSet` - Create a full set of look-around assertions.
- `fn singleton(look: Look) -> LookSet` - Create a look-around set containing the look-around assertion given.
- `fn len(self: Self) -> usize` - Returns the total number of look-around assertions in this set.
- `fn is_empty(self: Self) -> bool` - Returns true if and only if this set is empty.
- `fn contains(self: Self, look: Look) -> bool` - Returns true if and only if the given look-around assertion is in this
- `fn contains_anchor(self: &Self) -> bool` - Returns true if and only if this set contains any anchor assertions.
- `fn contains_anchor_haystack(self: &Self) -> bool` - Returns true if and only if this set contains any "start/end of
- `fn contains_anchor_line(self: &Self) -> bool` - Returns true if and only if this set contains any "start/end of line"
- `fn contains_anchor_lf(self: &Self) -> bool` - Returns true if and only if this set contains any "start/end of line"
- `fn contains_anchor_crlf(self: &Self) -> bool` - Returns true if and only if this set contains any "start/end of line"
- `fn contains_word(self: Self) -> bool` - Returns true if and only if this set contains any word boundary or
- `fn contains_word_unicode(self: Self) -> bool` - Returns true if and only if this set contains any Unicode word boundary
- `fn contains_word_ascii(self: Self) -> bool` - Returns true if and only if this set contains any ASCII word boundary
- `fn iter(self: Self) -> LookSetIter` - Returns an iterator over all of the look-around assertions in this set.
- `fn insert(self: Self, look: Look) -> LookSet` - Return a new set that is equivalent to the original, but with the given
- `fn set_insert(self: & mut Self, look: Look)` - Updates this set in place with the result of inserting the given
- `fn remove(self: Self, look: Look) -> LookSet` - Return a new set that is equivalent to the original, but with the given
- `fn set_remove(self: & mut Self, look: Look)` - Updates this set in place with the result of removing the given
- `fn subtract(self: Self, other: LookSet) -> LookSet` - Returns a new set that is the result of subtracting the given set from
- `fn set_subtract(self: & mut Self, other: LookSet)` - Updates this set in place with the result of subtracting the given set
- `fn union(self: Self, other: LookSet) -> LookSet` - Returns a new set that is the union of this and the one given.
- `fn set_union(self: & mut Self, other: LookSet)` - Updates this set in place with the result of unioning it with the one
- `fn intersect(self: Self, other: LookSet) -> LookSet` - Returns a new set that is the intersection of this and the one given.
- `fn set_intersect(self: & mut Self, other: LookSet)` - Updates this set in place with the result of intersecting it with the
- `fn read_repr(slice: &[u8]) -> LookSet` - Return a `LookSet` from the slice given as a native endian 32-bit
- `fn write_repr(self: Self, slice: & mut [u8])` - Write a `LookSet` as a native endian 32-bit integer to the beginning
- `fn available(self: Self) -> Result<(), UnicodeWordBoundaryError>` - Checks that all assertions in this set can be matched.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_automata::util::look::LookSetIter

*Struct*

An iterator over all look-around assertions in a [`LookSet`].

This iterator is created by [`LookSet::iter`].

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<Look>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## regex_automata::util::look::UnicodeWordBoundaryError

*Struct*

An error that occurs when the Unicode-aware `\w` class is unavailable.

This error can occur when the data tables necessary for the Unicode aware
Perl character class `\w` are unavailable. The `\w` class is used to
determine whether a codepoint is considered a word character or not when
determining whether a Unicode aware `\b` (or `\B`) matches at a particular
position.

This error can only occur when the `unicode-word-boundary` feature is
disabled.

**Tuple Struct**: `()`

**Methods:**

- `fn check() -> Result<(), UnicodeWordBoundaryError>` - Returns an error if and only if Unicode word boundary data is

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



