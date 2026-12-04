**aho_corasick > util > search**

# Module: util::search

## Contents

**Structs**

- [`Input`](#input) - The configuration and the haystack to use for an Aho-Corasick search.
- [`Match`](#match) - A representation of a match reported by an Aho-Corasick searcher.
- [`Span`](#span) - A representation of a range in a haystack.

**Enums**

- [`Anchored`](#anchored) - The type of anchored search to perform.
- [`MatchKind`](#matchkind) - A knob for controlling the match semantics of an Aho-Corasick automaton.
- [`StartKind`](#startkind) - The kind of anchored starting configurations to support in an Aho-Corasick

---

## aho_corasick::util::search::Anchored

*Enum*

The type of anchored search to perform.

If an Aho-Corasick searcher does not support the anchored mode selected,
then the search will return an error or panic, depending on whether a
fallible or an infallible routine was called.

**Variants:**
- `No` - Run an unanchored search. This means a match may occur anywhere at or
- `Yes` - Run an anchored search. This means that a match must begin at the start

**Methods:**

- `fn is_anchored(self: &Self) -> bool` - Returns true if and only if this anchor mode corresponds to an anchored

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## aho_corasick::util::search::Input

*Struct*

The configuration and the haystack to use for an Aho-Corasick search.

When executing a search, there are a few parameters one might want to
configure:

* The haystack to search, provided to the [`Input::new`] constructor. This
is the only required parameter.
* The span _within_ the haystack to limit a search to. (The default
is the entire haystack.) This is configured via [`Input::span`] or
[`Input::range`].
* Whether to run an unanchored (matches can occur anywhere after the
start of the search) or anchored (matches can only occur beginning at
the start of the search) search. Unanchored search is the default. This is
configured via [`Input::anchored`].
* Whether to quit the search as soon as a match has been found, regardless
of the [`MatchKind`] that the searcher was built with. This is configured
via [`Input::earliest`].

For most cases, the defaults for all optional parameters are appropriate.
The utility of this type is that it keeps the default or common case simple
while permitting tweaking parameters in more niche use cases while reusing
the same search APIs.

# Valid bounds and search termination

An `Input` permits setting the bounds of a search via either
[`Input::span`] or [`Input::range`]. The bounds set must be valid, or
else a panic will occur. Bounds are valid if and only if:

* The bounds represent a valid range into the input's haystack.
* **or** the end bound is a valid ending bound for the haystack *and*
the start bound is exactly one greater than the end bound.

In the latter case, [`Input::is_done`] will return true and indicates any
search receiving such an input should immediately return with no match.

Other than representing "search is complete," the `Input::span` and
`Input::range` APIs are never necessary. Instead, callers can slice the
haystack instead, e.g., with `&haystack[start..end]`. With that said, they
can be more convenient than slicing because the match positions reported
when using `Input::span` or `Input::range` are in terms of the original
haystack. If you instead use `&haystack[start..end]`, then you'll need to
add `start` to any match position returned in order for it to be a correct
index into `haystack`.

# Example: `&str` and `&[u8]` automatically convert to an `Input`

There is a `From<&T> for Input` implementation for all `T: AsRef<[u8]>`.
Additionally, the [`AhoCorasick`](crate::AhoCorasick) search APIs accept
a `Into<Input>`. These two things combined together mean you can provide
things like `&str` and `&[u8]` to search APIs when the defaults are
suitable, but also an `Input` when they're not. For example:

```
use aho_corasick::{AhoCorasick, Anchored, Input, Match, StartKind};

// Build a searcher that supports both unanchored and anchored modes.
let ac = AhoCorasick::builder()
    .start_kind(StartKind::Both)
    .build(&["abcd", "b"])
    .unwrap();
let haystack = "abcd";

// A search using default parameters is unanchored. With standard
// semantics, this finds `b` first.
assert_eq!(
    Some(Match::must(1, 1..2)),
    ac.find(haystack),
);
// Using the same 'find' routine, we can provide an 'Input' explicitly
// that is configured to do an anchored search. Since 'b' doesn't start
// at the beginning of the search, it is not reported as a match.
assert_eq!(
    Some(Match::must(0, 0..4)),
    ac.find(Input::new(haystack).anchored(Anchored::Yes)),
);
```

**Generic Parameters:**
- 'h

**Methods:**

- `fn new<H>(haystack: &'h H) -> Input<'h>` - Create a new search configuration for the given haystack.
- `fn span<S>(self: Self, span: S) -> Input<'h>` - Set the span for this search.
- `fn range<R>(self: Self, range: R) -> Input<'h>` - Like `Input::span`, but accepts any range instead.
- `fn anchored(self: Self, mode: Anchored) -> Input<'h>` - Sets the anchor mode of a search.
- `fn earliest(self: Self, yes: bool) -> Input<'h>` - Whether to execute an "earliest" search or not.
- `fn set_span<S>(self: & mut Self, span: S)` - Set the span for this search configuration.
- `fn set_range<R>(self: & mut Self, range: R)` - Set the span for this search configuration given any range.
- `fn set_start(self: & mut Self, start: usize)` - Set the starting offset for the span for this search configuration.
- `fn set_end(self: & mut Self, end: usize)` - Set the ending offset for the span for this search configuration.
- `fn set_anchored(self: & mut Self, mode: Anchored)` - Set the anchor mode of a search.
- `fn set_earliest(self: & mut Self, yes: bool)` - Set whether the search should execute in "earliest" mode or not.
- `fn haystack(self: &Self) -> &[u8]` - Return a borrow of the underlying haystack as a slice of bytes.
- `fn start(self: &Self) -> usize` - Return the start position of this search.
- `fn end(self: &Self) -> usize` - Return the end position of this search.
- `fn get_span(self: &Self) -> Span` - Return the span for this search configuration.
- `fn get_range(self: &Self) -> Range<usize>` - Return the span as a range for this search configuration.
- `fn get_anchored(self: &Self) -> Anchored` - Return the anchored mode for this search configuration.
- `fn get_earliest(self: &Self) -> bool` - Return whether this search should execute in "earliest" mode.
- `fn is_done(self: &Self) -> bool` - Return true if this input has been exhausted, which in turn means all

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **From**
  - `fn from(haystack: &'h H) -> Input<'h>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## aho_corasick::util::search::Match

*Struct*

A representation of a match reported by an Aho-Corasick searcher.

A match has two essential pieces of information: the [`PatternID`] that
matches, and the [`Span`] of the match in a haystack.

The pattern is identified by an ID, which corresponds to its position
(starting from `0`) relative to other patterns used to construct the
corresponding searcher. If only a single pattern is provided, then all
matches are guaranteed to have a pattern ID of `0`.

Every match reported by a searcher guarantees that its span has its start
offset as less than or equal to its end offset.

**Methods:**

- `fn new<S>(pattern: PatternID, span: S) -> Match` - Create a new match from a pattern ID and a span.
- `fn must<S>(pattern: usize, span: S) -> Match` - Create a new match from a pattern ID and a byte offset span.
- `fn pattern(self: &Self) -> PatternID` - Returns the ID of the pattern that matched.
- `fn start(self: &Self) -> usize` - The starting position of the match.
- `fn end(self: &Self) -> usize` - The ending position of the match.
- `fn range(self: &Self) -> core::ops::Range<usize>` - Returns the match span as a range.
- `fn span(self: &Self) -> Span` - Returns the span for this match.
- `fn is_empty(self: &Self) -> bool` - Returns true when the span in this match is empty.
- `fn len(self: &Self) -> usize` - Returns the length of this match.
- `fn offset(self: &Self, offset: usize) -> Match` - Returns a new match with `offset` added to its span's `start` and `end`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## aho_corasick::util::search::MatchKind

*Enum*

A knob for controlling the match semantics of an Aho-Corasick automaton.

There are two generally different ways that Aho-Corasick automatons can
report matches. The first way is the "standard" approach that results from
implementing most textbook explanations of Aho-Corasick. The second way is
to report only the leftmost non-overlapping matches. The leftmost approach
is in turn split into two different ways of resolving ambiguous matches:
leftmost-first and leftmost-longest.

The `Standard` match kind is the default and is the only one that supports
overlapping matches and stream searching. (Trying to find overlapping or
streaming matches using leftmost match semantics will result in an error in
fallible APIs and a panic when using infallibe APIs.) The `Standard` match
kind will report matches as they are seen. When searching for overlapping
matches, then all possible matches are reported. When searching for
non-overlapping matches, the first match seen is reported. For example, for
non-overlapping matches, given the patterns `abcd` and `b` and the haystack
`abcdef`, only a match for `b` is reported since it is detected first. The
`abcd` match is never reported since it overlaps with the `b` match.

In contrast, the leftmost match kind always prefers the leftmost match
among all possible matches. Given the same example as above with `abcd` and
`b` as patterns and `abcdef` as the haystack, the leftmost match is `abcd`
since it begins before the `b` match, even though the `b` match is detected
before the `abcd` match. In this case, the `b` match is not reported at all
since it overlaps with the `abcd` match.

The difference between leftmost-first and leftmost-longest is in how they
resolve ambiguous matches when there are multiple leftmost matches to
choose from. Leftmost-first always chooses the pattern that was provided
earliest, where as leftmost-longest always chooses the longest matching
pattern. For example, given the patterns `a` and `ab` and the subject
string `ab`, the leftmost-first match is `a` but the leftmost-longest match
is `ab`. Conversely, if the patterns were given in reverse order, i.e.,
`ab` and `a`, then both the leftmost-first and leftmost-longest matches
would be `ab`. Stated differently, the leftmost-first match depends on the
order in which the patterns were given to the Aho-Corasick automaton.
Because of that, when leftmost-first matching is used, if a pattern `A`
that appears before a pattern `B` is a prefix of `B`, then it is impossible
to ever observe a match of `B`.

If you're not sure which match kind to pick, then stick with the standard
kind, which is the default. In particular, if you need overlapping or
streaming matches, then you _must_ use the standard kind. The leftmost
kinds are useful in specific circumstances. For example, leftmost-first can
be very useful as a way to implement match priority based on the order of
patterns given and leftmost-longest can be useful for dictionary searching
such that only the longest matching words are reported.

# Relationship with regular expression alternations

Understanding match semantics can be a little tricky, and one easy way
to conceptualize non-overlapping matches from an Aho-Corasick automaton
is to think about them as a simple alternation of literals in a regular
expression. For example, let's say we wanted to match the strings
`Sam` and `Samwise`, which would turn into the regex `Sam|Samwise`. It
turns out that regular expression engines have two different ways of
matching this alternation. The first way, leftmost-longest, is commonly
found in POSIX compatible implementations of regular expressions (such as
`grep`). The second way, leftmost-first, is commonly found in backtracking
implementations such as Perl. (Some regex engines, such as RE2 and Rust's
regex engine do not use backtracking, but still implement leftmost-first
semantics in an effort to match the behavior of dominant backtracking
regex engines such as those found in Perl, Ruby, Python, Javascript and
PHP.)

That is, when matching `Sam|Samwise` against `Samwise`, a POSIX regex
will match `Samwise` because it is the longest possible match, but a
Perl-like regex will match `Sam` since it appears earlier in the
alternation. Indeed, the regex `Sam|Samwise` in a Perl-like regex engine
will never match `Samwise` since `Sam` will always have higher priority.
Conversely, matching the regex `Samwise|Sam` against `Samwise` will lead to
a match of `Samwise` in both POSIX and Perl-like regexes since `Samwise` is
still longest match, but it also appears earlier than `Sam`.

The "standard" match semantics of Aho-Corasick generally don't correspond
to the match semantics of any large group of regex implementations, so
there's no direct analogy that can be made here. Standard match semantics
are generally useful for overlapping matches, or if you just want to see
matches as they are detected.

The main conclusion to draw from this section is that the match semantics
can be tweaked to precisely match either Perl-like regex alternations or
POSIX regex alternations.

**Variants:**
- `Standard` - Use standard match semantics, which support overlapping matches. When
- `LeftmostFirst` - Use leftmost-first match semantics, which reports leftmost matches.
- `LeftmostLongest` - Use leftmost-longest match semantics, which reports leftmost matches.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> MatchKind`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## aho_corasick::util::search::Span

*Struct*

A representation of a range in a haystack.

A span corresponds to the starting and ending _byte offsets_ of a
contiguous region of bytes. The starting offset is inclusive while the
ending offset is exclusive. That is, a span is a half-open interval.

A span is used to report the offsets of a match, but it is also used to
convey which region of a haystack should be searched via routines like
[`Input::span`].

This is basically equivalent to a `std::ops::Range<usize>`, except this
type implements `Copy` which makes it more ergonomic to use in the context
of this crate. Indeed, `Span` exists only because `Range<usize>` does
not implement `Copy`. Like a range, this implements `Index` for `[u8]`
and `str`, and `IndexMut` for `[u8]`. For convenience, this also impls
`From<Range>`, which means things like `Span::from(5..10)` work.

There are no constraints on the values of a span. It is, for example, legal
to create a span where `start > end`.

**Fields:**
- `start: usize` - The start offset of the span, inclusive.
- `end: usize` - The end offset of the span, exclusive.

**Methods:**

- `fn range(self: &Self) -> Range<usize>` - Returns this span as a range.
- `fn is_empty(self: &Self) -> bool` - Returns true when this span is empty. That is, when `start >= end`.
- `fn len(self: &Self) -> usize` - Returns the length of this span.
- `fn contains(self: &Self, offset: usize) -> bool` - Returns true when the given offset is contained within this span.
- `fn offset(self: &Self, offset: usize) -> Span` - Returns a new span with `offset` added to this span's `start` and `end`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, range: &Range<usize>) -> bool`
- **From**
  - `fn from(range: Range<usize>) -> Span`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## aho_corasick::util::search::StartKind

*Enum*

The kind of anchored starting configurations to support in an Aho-Corasick
searcher.

Depending on which searcher is used internally by
[`AhoCorasick`](crate::AhoCorasick), supporting both unanchored
and anchored searches can be quite costly. For this reason,
[`AhoCorasickBuilder::start_kind`](crate::AhoCorasickBuilder::start_kind)
can be used to configure whether your searcher supports unanchored,
anchored or both kinds of searches.

This searcher configuration knob works in concert with the search time
configuration [`Input::anchored`]. Namely, if one requests an unsupported
anchored mode, then the search will either panic or return an error,
depending on whether you're using infallible or fallibe APIs, respectively.

`AhoCorasick` by default only supports unanchored searches.

**Variants:**
- `Both` - Support both anchored and unanchored searches.
- `Unanchored` - Support only unanchored searches. Requesting an anchored search will
- `Anchored` - Support only anchored searches. Requesting an unanchored search will

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> StartKind`
- **Clone**
  - `fn clone(self: &Self) -> Self`



