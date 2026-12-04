**aho_corasick > util > prefilter**

# Module: util::prefilter

## Contents

**Structs**

- [`Prefilter`](#prefilter) - A prefilter for accelerating a search.

**Enums**

- [`Candidate`](#candidate) - A candidate is the result of running a prefilter on a haystack at a

---

## aho_corasick::util::prefilter::Candidate

*Enum*

A candidate is the result of running a prefilter on a haystack at a
particular position.

The result is either no match, a confirmed match or a possible match.

When no match is returned, the prefilter is guaranteeing that no possible
match can be found in the haystack, and the caller may trust this. That is,
all correct prefilters must never report false negatives.

In some cases, a prefilter can confirm a match very quickly, in which case,
the caller may use this to stop what it's doing and report the match. In
this case, prefilter implementations must never report a false positive.
In other cases, the prefilter can only report a potential match, in which
case the callers must attempt to confirm the match. In this case, prefilter
implementations are permitted to return false positives.

**Variants:**
- `None` - No match was found. Since false negatives are not possible, this means
- `Match(crate::Match)` - A confirmed match was found. Callers do not need to confirm it.
- `PossibleStartOfMatch(usize)` - The start of a possible match was found. Callers must confirm it before

**Methods:**

- `fn into_option(self: Self) -> Option<usize>` - Convert this candidate into an option. This is useful when callers

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## aho_corasick::util::prefilter::Prefilter

*Struct*

A prefilter for accelerating a search.

This crate uses prefilters in the core search implementations to accelerate
common cases. They typically only apply to cases where there are a small
number of patterns (less than 100 or so), but when they do, thoughput can
be boosted considerably, perhaps by an order of magnitude. When a prefilter
is active, it is used whenever a search enters an automaton's start state.

Currently, prefilters cannot be constructed by
callers. A `Prefilter` can only be accessed via the
[`Automaton::prefilter`](crate::automaton::Automaton::prefilter)
method and used to execute a search. In other words, a prefilter can be
used to optimize your own search implementation if necessary, but cannot do
much else. If you have a use case for more APIs, please submit an issue.

**Methods:**

- `fn find_in(self: &Self, haystack: &[u8], span: Span) -> Candidate` - Execute a search in the haystack within the span given. If a match or

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



