**aho_corasick > ahocorasick**

# Module: ahocorasick

## Contents

**Structs**

- [`AhoCorasick`](#ahocorasick) - An automaton for searching multiple strings in linear time.
- [`AhoCorasickBuilder`](#ahocorasickbuilder) - A builder for configuring an Aho-Corasick automaton.
- [`FindIter`](#finditer) - An iterator of non-overlapping matches in a particular haystack.
- [`FindOverlappingIter`](#findoverlappingiter) - An iterator of overlapping matches in a particular haystack.
- [`StreamFindIter`](#streamfinditer) - An iterator that reports Aho-Corasick matches in a stream.

**Enums**

- [`AhoCorasickKind`](#ahocorasickkind) - The type of Aho-Corasick implementation to use in an [`AhoCorasick`]

---

## aho_corasick::ahocorasick::AhoCorasick

*Struct*

An automaton for searching multiple strings in linear time.

The `AhoCorasick` type supports a few basic ways of constructing an
automaton, with the default being [`AhoCorasick::new`]. However, there
are a fair number of configurable options that can be set by using
[`AhoCorasickBuilder`] instead. Such options include, but are not limited
to, how matches are determined, simple case insensitivity, whether to use a
DFA or not and various knobs for controlling the space-vs-time trade offs
taken when building the automaton.

# Resource usage

Aho-Corasick automatons are always constructed in `O(p)` time, where
`p` is the combined length of all patterns being searched. With that
said, building an automaton can be fairly costly because of high constant
factors, particularly when enabling the [DFA](AhoCorasickKind::DFA) option
with [`AhoCorasickBuilder::kind`]. For this reason, it's generally a good
idea to build an automaton once and reuse it as much as possible.

Aho-Corasick automatons can also use a fair bit of memory. To get
a concrete idea of how much memory is being used, try using the
[`AhoCorasick::memory_usage`] method.

To give a quick idea of the differences between Aho-Corasick
implementations and their resource usage, here's a sample of construction
times and heap memory used after building an automaton from 100,000
randomly selected titles from Wikipedia:

* 99MB for a [`noncontiguous::NFA`] in 240ms.
* 21MB for a [`contiguous::NFA`] in 275ms.
* 1.6GB for a [`dfa::DFA`] in 1.88s.

(Note that the memory usage above reflects the size of each automaton and
not peak memory usage. For example, building a contiguous NFA requires
first building a noncontiguous NFA. Once the contiguous NFA is built, the
noncontiguous NFA is freed.)

This experiment very strongly argues that a contiguous NFA is often the
best balance in terms of resource usage. It takes a little longer to build,
but its memory usage is quite small. Its search speed (not listed) is
also often faster than a noncontiguous NFA, but a little slower than a
DFA. Indeed, when no specific [`AhoCorasickKind`] is used (which is the
default), a contiguous NFA is used in most cases.

The only "catch" to using a contiguous NFA is that, because of its variety
of compression tricks, it may not be able to support automatons as large as
what the noncontiguous NFA supports. In which case, building a contiguous
NFA will fail and (by default) `AhoCorasick` will automatically fall
back to a noncontiguous NFA. (This typically only happens when building
automatons from millions of patterns.) Otherwise, the small additional time
for building a contiguous NFA is almost certainly worth it.

# Cloning

The `AhoCorasick` type uses thread safe reference counting internally. It
is guaranteed that it is cheap to clone.

# Search configuration

Most of the search routines accept anything that can be cheaply converted
to an [`Input`]. This includes `&[u8]`, `&str` and `Input` itself.

# Construction failure

It is generally possible for building an Aho-Corasick automaton to fail.
Construction can fail in generally one way: when the inputs provided are
too big. Whether that's a pattern that is too long, too many patterns
or some combination of both. A first approximation for the scale at which
construction can fail is somewhere around "millions of patterns."

For that reason, if you're building an Aho-Corasick automaton from
untrusted input (or input that doesn't have any reasonable bounds on its
size), then it is strongly recommended to handle the possibility of an
error.

If you're constructing an Aho-Corasick automaton from static or trusted
data, then it is likely acceptable to panic (by calling `unwrap()` or
`expect()`) if construction fails.

# Fallibility

The `AhoCorasick` type provides a number of methods for searching, as one
might expect. Depending on how the Aho-Corasick automaton was built and
depending on the search configuration, it is possible for a search to
return an error. Since an error is _never_ dependent on the actual contents
of the haystack, this type provides both infallible and fallible methods
for searching. The infallible methods panic if an error occurs, and can be
used for convenience and when you know the search will never return an
error.

For example, the [`AhoCorasick::find_iter`] method is the infallible
version of the [`AhoCorasick::try_find_iter`] method.

Examples of errors that can occur:

* Running a search that requires [`MatchKind::Standard`] semantics (such
as a stream or overlapping search) with an automaton that was built with
[`MatchKind::LeftmostFirst`] or [`MatchKind::LeftmostLongest`] semantics.
* Running an anchored search with an automaton that only supports
unanchored searches. (By default, `AhoCorasick` only supports unanchored
searches. But this can be toggled with [`AhoCorasickBuilder::start_kind`].)
* Running an unanchored search with an automaton that only supports
anchored searches.

The common thread between the different types of errors is that they are
all rooted in the automaton construction and search configurations. If
those configurations are a static property of your program, then it is
reasonable to call infallible routines since you know an error will never
occur. And if one _does_ occur, then it's a bug in your program.

To re-iterate, if the patterns, build or search configuration come from
user or untrusted data, then you should handle errors at build or search
time. If only the haystack comes from user or untrusted data, then there
should be no need to handle errors anywhere and it is generally encouraged
to `unwrap()` (or `expect()`) both build and search time calls.

# Examples

This example shows how to search for occurrences of multiple patterns
simultaneously in a case insensitive fashion. Each match includes the
pattern that matched along with the byte offsets of the match.

```
use aho_corasick::{AhoCorasick, PatternID};

let patterns = &["apple", "maple", "snapple"];
let haystack = "Nobody likes maple in their apple flavored Snapple.";

let ac = AhoCorasick::builder()
    .ascii_case_insensitive(true)
    .build(patterns)
    .unwrap();
let mut matches = vec![];
for mat in ac.find_iter(haystack) {
    matches.push((mat.pattern(), mat.start(), mat.end()));
}
assert_eq!(matches, vec![
    (PatternID::must(1), 13, 18),
    (PatternID::must(0), 28, 33),
    (PatternID::must(2), 43, 50),
]);
```

This example shows how to replace matches with some other string:

```
use aho_corasick::AhoCorasick;

let patterns = &["fox", "brown", "quick"];
let haystack = "The quick brown fox.";
let replace_with = &["sloth", "grey", "slow"];

let ac = AhoCorasick::new(patterns).unwrap();
let result = ac.replace_all(haystack, replace_with);
assert_eq!(result, "The slow grey sloth.");
```

**Methods:**

- `fn new<I, P>(patterns: I) -> Result<AhoCorasick, BuildError>` - Create a new Aho-Corasick automaton using the default configuration.
- `fn builder() -> AhoCorasickBuilder` - A convenience method for returning a new Aho-Corasick builder.
- `fn kind(self: &Self) -> AhoCorasickKind` - Returns the kind of the Aho-Corasick automaton used by this searcher.
- `fn start_kind(self: &Self) -> StartKind` - Returns the type of starting search configuration supported by this
- `fn match_kind(self: &Self) -> MatchKind` - Returns the match kind used by this automaton.
- `fn min_pattern_len(self: &Self) -> usize` - Returns the length of the shortest pattern matched by this automaton.
- `fn max_pattern_len(self: &Self) -> usize` - Returns the length of the longest pattern matched by this automaton.
- `fn patterns_len(self: &Self) -> usize` - Return the total number of patterns matched by this automaton.
- `fn memory_usage(self: &Self) -> usize` - Returns the approximate total amount of heap used by this automaton, in
- `fn try_find<'h, I>(self: &Self, input: I) -> Result<Option<Match>, MatchError>` - Returns the location of the first match according to the match
- `fn try_find_overlapping<'h, I>(self: &Self, input: I, state: & mut OverlappingState) -> Result<(), MatchError>` - Returns the location of the first overlapping match in the given
- `fn try_find_iter<'a, 'h, I>(self: &'a Self, input: I) -> Result<FindIter<'a, 'h>, MatchError>` - Returns an iterator of non-overlapping matches, using the match
- `fn try_find_overlapping_iter<'a, 'h, I>(self: &'a Self, input: I) -> Result<FindOverlappingIter<'a, 'h>, MatchError>` - Returns an iterator of overlapping matches.
- `fn try_replace_all<B>(self: &Self, haystack: &str, replace_with: &[B]) -> Result<String, MatchError>` - Replace all matches with a corresponding value in the `replace_with`
- `fn try_replace_all_bytes<B>(self: &Self, haystack: &[u8], replace_with: &[B]) -> Result<Vec<u8>, MatchError>` - Replace all matches using raw bytes with a corresponding value in the
- `fn try_replace_all_with<F>(self: &Self, haystack: &str, dst: & mut String, replace_with: F) -> Result<(), MatchError>` - Replace all matches using a closure called on each match.
- `fn try_replace_all_with_bytes<F>(self: &Self, haystack: &[u8], dst: & mut Vec<u8>, replace_with: F) -> Result<(), MatchError>` - Replace all matches using raw bytes with a closure called on each
- `fn try_stream_find_iter<'a, R>(self: &'a Self, rdr: R) -> Result<StreamFindIter<'a, R>, MatchError>` - Returns an iterator of non-overlapping matches in the given
- `fn try_stream_replace_all<R, W, B>(self: &Self, rdr: R, wtr: W, replace_with: &[B]) -> Result<(), std::io::Error>` - Search for and replace all matches of this automaton in
- `fn try_stream_replace_all_with<R, W, F>(self: &Self, rdr: R, wtr: W, replace_with: F) -> Result<(), std::io::Error>` - Search the given reader and replace all matches of this automaton
- `fn is_match<'h, I>(self: &Self, input: I) -> bool` - Returns true if and only if this automaton matches the haystack at any
- `fn find<'h, I>(self: &Self, input: I) -> Option<Match>` - Returns the location of the first match according to the match
- `fn find_overlapping<'h, I>(self: &Self, input: I, state: & mut OverlappingState)` - Returns the location of the first overlapping match in the given
- `fn find_iter<'a, 'h, I>(self: &'a Self, input: I) -> FindIter<'a, 'h>` - Returns an iterator of non-overlapping matches, using the match
- `fn find_overlapping_iter<'a, 'h, I>(self: &'a Self, input: I) -> FindOverlappingIter<'a, 'h>` - Returns an iterator of overlapping matches. Stated differently, this
- `fn replace_all<B>(self: &Self, haystack: &str, replace_with: &[B]) -> String` - Replace all matches with a corresponding value in the `replace_with`
- `fn replace_all_bytes<B>(self: &Self, haystack: &[u8], replace_with: &[B]) -> Vec<u8>` - Replace all matches using raw bytes with a corresponding value in the
- `fn replace_all_with<F>(self: &Self, haystack: &str, dst: & mut String, replace_with: F)` - Replace all matches using a closure called on each match.
- `fn replace_all_with_bytes<F>(self: &Self, haystack: &[u8], dst: & mut Vec<u8>, replace_with: F)` - Replace all matches using raw bytes with a closure called on each
- `fn stream_find_iter<'a, R>(self: &'a Self, rdr: R) -> StreamFindIter<'a, R>` - Returns an iterator of non-overlapping matches in the given

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## aho_corasick::ahocorasick::AhoCorasickBuilder

*Struct*

A builder for configuring an Aho-Corasick automaton.

# Quick advice

* Use [`AhoCorasickBuilder::match_kind`] to configure your searcher
with [`MatchKind::LeftmostFirst`] if you want to match how backtracking
regex engines execute searches for `pat1|pat2|..|patN`. Use
[`MatchKind::LeftmostLongest`] if you want to match how POSIX regex engines
do it.
* If you need an anchored search, use [`AhoCorasickBuilder::start_kind`] to
set the [`StartKind::Anchored`] mode since [`StartKind::Unanchored`] is the
default. Or just use [`StartKind::Both`] to support both types of searches.
* You might want to use [`AhoCorasickBuilder::kind`] to set your searcher
to always use a [`AhoCorasickKind::DFA`] if search speed is critical and
memory usage isn't a concern. Otherwise, not setting a kind will probably
make the right choice for you. Beware that if you use [`StartKind::Both`]
to build a searcher that supports both unanchored and anchored searches
_and_ you set [`AhoCorasickKind::DFA`], then the DFA will essentially be
duplicated to support both simultaneously. This results in very high memory
usage.
* For all other options, their defaults are almost certainly what you want.

**Methods:**

- `fn new() -> AhoCorasickBuilder` - Create a new builder for configuring an Aho-Corasick automaton.
- `fn build<I, P>(self: &Self, patterns: I) -> Result<AhoCorasick, BuildError>` - Build an Aho-Corasick automaton using the configuration set on this
- `fn match_kind(self: & mut Self, kind: MatchKind) -> & mut AhoCorasickBuilder` - Set the desired match semantics.
- `fn start_kind(self: & mut Self, kind: StartKind) -> & mut AhoCorasickBuilder` - Sets the starting state configuration for the automaton.
- `fn ascii_case_insensitive(self: & mut Self, yes: bool) -> & mut AhoCorasickBuilder` - Enable ASCII-aware case insensitive matching.
- `fn kind(self: & mut Self, kind: Option<AhoCorasickKind>) -> & mut AhoCorasickBuilder` - Choose the type of underlying automaton to use.
- `fn prefilter(self: & mut Self, yes: bool) -> & mut AhoCorasickBuilder` - Enable heuristic prefilter optimizations.
- `fn dense_depth(self: & mut Self, depth: usize) -> & mut AhoCorasickBuilder` - Set the limit on how many states use a dense representation for their
- `fn byte_classes(self: & mut Self, yes: bool) -> & mut AhoCorasickBuilder` - A debug settting for whether to attempt to shrink the size of the

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## aho_corasick::ahocorasick::AhoCorasickKind

*Enum*

The type of Aho-Corasick implementation to use in an [`AhoCorasick`]
searcher.

This is principally used as an input to the
[`AhoCorasickBuilder::start_kind`] method. Its documentation goes into more
detail about each choice.

**Variants:**
- `NoncontiguousNFA` - Use a noncontiguous NFA.
- `ContiguousNFA` - Use a contiguous NFA.
- `DFA` - Use a DFA. Warning: DFAs typically use a large amount of memory.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## aho_corasick::ahocorasick::FindIter

*Struct*

An iterator of non-overlapping matches in a particular haystack.

This iterator yields matches according to the [`MatchKind`] used by this
automaton.

This iterator is constructed via the [`AhoCorasick::find_iter`] and
[`AhoCorasick::try_find_iter`] methods.

The lifetime `'a` refers to the lifetime of the `AhoCorasick` automaton.

The lifetime `'h` refers to the lifetime of the haystack being searched.

**Generic Parameters:**
- 'a
- 'h

**Tuple Struct**: `()`

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<Match>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## aho_corasick::ahocorasick::FindOverlappingIter

*Struct*

An iterator of overlapping matches in a particular haystack.

This iterator will report all possible matches in a particular haystack,
even when the matches overlap.

This iterator is constructed via the [`AhoCorasick::find_overlapping_iter`]
and [`AhoCorasick::try_find_overlapping_iter`] methods.

The lifetime `'a` refers to the lifetime of the `AhoCorasick` automaton.

The lifetime `'h` refers to the lifetime of the haystack being searched.

**Generic Parameters:**
- 'a
- 'h

**Tuple Struct**: `()`

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<Match>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## aho_corasick::ahocorasick::StreamFindIter

*Struct*

An iterator that reports Aho-Corasick matches in a stream.

This iterator yields elements of type `Result<Match, std::io::Error>`,
where an error is reported if there was a problem reading from the
underlying stream. The iterator terminates only when the underlying stream
reaches `EOF`.

This iterator is constructed via the [`AhoCorasick::stream_find_iter`] and
[`AhoCorasick::try_stream_find_iter`] methods.

The type variable `R` refers to the `io::Read` stream that is being read
from.

The lifetime `'a` refers to the lifetime of the corresponding
[`AhoCorasick`] searcher.

**Generic Parameters:**
- 'a
- R

**Tuple Struct**: `()`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<Result<Match, std::io::Error>>`



