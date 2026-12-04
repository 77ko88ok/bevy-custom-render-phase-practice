**regex_automata > nfa > thompson > nfa**

# Module: nfa::thompson::nfa

## Contents

**Structs**

- [`DenseTransitions`](#densetransitions) - A sequence of transitions used to represent a dense state.
- [`NFA`](#nfa) - A byte oriented Thompson non-deterministic finite automaton (NFA).
- [`PatternIter`](#patterniter) - An iterator over all pattern IDs in an NFA.
- [`SparseTransitions`](#sparsetransitions) - A sequence of transitions used to represent a sparse state.
- [`Transition`](#transition) - A single transition to another state.

**Enums**

- [`State`](#state) - A state in an NFA.

---

## regex_automata::nfa::thompson::nfa::DenseTransitions

*Struct*

A sequence of transitions used to represent a dense state.

This is the primary representation of a [`Dense`](State::Dense) state. It
provides constant time matching. That is, given a byte in a haystack and
a `DenseTransitions`, one can determine if the state matches in constant
time.

This is in contrast to `SparseTransitions`, whose time complexity is
necessarily bigger than constant time. Also in contrast, `DenseTransitions`
usually requires (much) more heap memory.

**Fields:**
- `transitions: alloc::boxed::Box<[crate::StateID]>` - A dense representation of this state's transitions on the heap. This

**Methods:**

- `fn matches(self: &Self, haystack: &[u8], at: usize) -> Option<StateID>` - This follows the matching transition for a particular byte.
- `fn matches_byte(self: &Self, byte: u8) -> Option<StateID>` - This follows the matching transition for a particular byte.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## regex_automata::nfa::thompson::nfa::NFA

*Struct*

A byte oriented Thompson non-deterministic finite automaton (NFA).

A Thompson NFA is a finite state machine that permits unconditional epsilon
transitions, but guarantees that there exists at most one non-epsilon
transition for each element in the alphabet for each state.

An NFA may be used directly for searching, for analysis or to build
a deterministic finite automaton (DFA).

# Cheap clones

Since an NFA is a core data type in this crate that many other regex
engines are based on top of, it is convenient to give ownership of an NFA
to said regex engines. Because of this, an NFA uses reference counting
internally. Therefore, it is cheap to clone and it is encouraged to do so.

# Capabilities

Using an NFA for searching via the
[`PikeVM`](crate::nfa::thompson::pikevm::PikeVM) provides the most amount
of "power" of any regex engine in this crate. Namely, it supports the
following in all cases:

1. Detection of a match.
2. Location of a match, including both the start and end offset, in a
single pass of the haystack.
3. Location of matching capturing groups.
4. Handles multiple patterns, including (1)-(3) when multiple patterns are
present.

# Capturing Groups

Groups refer to parenthesized expressions inside a regex pattern. They look
like this, where `exp` is an arbitrary regex:

* `(exp)` - An unnamed capturing group.
* `(?P<name>exp)` or `(?<name>exp)` - A named capturing group.
* `(?:exp)` - A non-capturing group.
* `(?i:exp)` - A non-capturing group that sets flags.

Only the first two forms are said to be _capturing_. Capturing
means that the last position at which they match is reportable. The
[`Captures`](crate::util::captures::Captures) type provides convenient
access to the match positions of capturing groups, which includes looking
up capturing groups by their name.

# Byte oriented

This NFA is byte oriented, which means that all of its transitions are
defined on bytes. In other words, the alphabet of an NFA consists of the
256 different byte values.

While DFAs nearly demand that they be byte oriented for performance
reasons, an NFA could conceivably be *Unicode codepoint* oriented. Indeed,
a previous version of this NFA supported both byte and codepoint oriented
modes. A codepoint oriented mode can work because an NFA fundamentally uses
a sparse representation of transitions, which works well with the large
sparse space of Unicode codepoints.

Nevertheless, this NFA is only byte oriented. This choice is primarily
driven by implementation simplicity, and also in part memory usage. In
practice, performance between the two is roughly comparable. However,
building a DFA (including a hybrid DFA) really wants a byte oriented NFA.
So if we do have a codepoint oriented NFA, then we also need to generate
byte oriented NFA in order to build an hybrid NFA/DFA. Thus, by only
generating byte oriented NFAs, we can produce one less NFA. In other words,
if we made our NFA codepoint oriented, we'd need to *also* make it support
a byte oriented mode, which is more complicated. But a byte oriented mode
can support everything.

# Differences with DFAs

At the theoretical level, the precise difference between an NFA and a DFA
is that, in a DFA, for every state, an input symbol unambiguously refers
to a single transition _and_ that an input symbol is required for each
transition. At a practical level, this permits DFA implementations to be
implemented at their core with a small constant number of CPU instructions
for each byte of input searched. In practice, this makes them quite a bit
faster than NFAs _in general_. Namely, in order to execute a search for any
Thompson NFA, one needs to keep track of a _set_ of states, and execute
the possible transitions on all of those states for each input symbol.
Overall, this results in much more overhead. To a first approximation, one
can expect DFA searches to be about an order of magnitude faster.

So why use an NFA at all? The main advantage of an NFA is that it takes
linear time (in the size of the pattern string after repetitions have been
expanded) to build and linear memory usage. A DFA, on the other hand, may
take exponential time and/or space to build. Even in non-pathological
cases, DFAs often take quite a bit more memory than their NFA counterparts,
_especially_ if large Unicode character classes are involved. Of course,
an NFA also provides additional capabilities. For example, it can match
Unicode word boundaries on non-ASCII text and resolve the positions of
capturing groups.

Note that a [`hybrid::regex::Regex`](crate::hybrid::regex::Regex) strikes a
good balance between an NFA and a DFA. It avoids the exponential build time
of a DFA while maintaining its fast search time. The downside of a hybrid
NFA/DFA is that in some cases it can be slower at search time than the NFA.
(It also has less functionality than a pure NFA. It cannot handle Unicode
word boundaries on non-ASCII text and cannot resolve capturing groups.)

# Example

This shows how to build an NFA with the default configuration and execute a
search using the Pike VM.

```
use regex_automata::{nfa::thompson::pikevm::PikeVM, Match};

let re = PikeVM::new(r"foo[0-9]+")?;
let mut cache = re.create_cache();
let mut caps = re.create_captures();

let expected = Some(Match::must(0, 0..8));
re.captures(&mut cache, b"foo12345", &mut caps);
assert_eq!(expected, caps.get_match());

# Ok::<(), Box<dyn std::error::Error>>(())
```

# Example: resolving capturing groups

This example shows how to parse some simple dates and extract the
components of each date via capturing groups.

```
# if cfg!(miri) { return Ok(()); } // miri takes too long
use regex_automata::{
    nfa::thompson::pikevm::PikeVM,
    util::captures::Captures,
};

let vm = PikeVM::new(r"(?P<y>\d{4})-(?P<m>\d{2})-(?P<d>\d{2})")?;
let mut cache = vm.create_cache();

let haystack = "2012-03-14, 2013-01-01 and 2014-07-05";
let all: Vec<Captures> = vm.captures_iter(
    &mut cache, haystack.as_bytes()
).collect();
// There should be a total of 3 matches.
assert_eq!(3, all.len());
// The year from the second match is '2013'.
let span = all[1].get_group_by_name("y").unwrap();
assert_eq!("2013", &haystack[span]);

# Ok::<(), Box<dyn std::error::Error>>(())
```

This example shows that only the last match of a capturing group is
reported, even if it had to match multiple times for an overall match
to occur.

```
use regex_automata::{nfa::thompson::pikevm::PikeVM, Span};

let re = PikeVM::new(r"([a-z]){4}")?;
let mut cache = re.create_cache();
let mut caps = re.create_captures();

let haystack = b"quux";
re.captures(&mut cache, haystack, &mut caps);
assert!(caps.is_match());
assert_eq!(Some(Span::from(3..4)), caps.get_group(1));

# Ok::<(), Box<dyn std::error::Error>>(())
```

**Tuple Struct**: `()`

**Methods:**

- `fn new(pattern: &str) -> Result<NFA, BuildError>` - Parse the given regular expression using a default configuration and
- `fn new_many<P>(patterns: &[P]) -> Result<NFA, BuildError>` - Parse the given regular expressions using a default configuration and
- `fn always_match() -> NFA` - Returns an NFA with a single regex pattern that always matches at every
- `fn never_match() -> NFA` - Returns an NFA that never matches at any position.
- `fn config() -> Config` - Return a default configuration for an `NFA`.
- `fn compiler() -> Compiler` - Return a compiler for configuring the construction of an `NFA`.
- `fn patterns(self: &Self) -> PatternIter` - Returns an iterator over all pattern identifiers in this NFA.
- `fn pattern_len(self: &Self) -> usize` - Returns the total number of regex patterns in this NFA.
- `fn start_anchored(self: &Self) -> StateID` - Return the state identifier of the initial anchored state of this NFA.
- `fn start_unanchored(self: &Self) -> StateID` - Return the state identifier of the initial unanchored state of this
- `fn start_pattern(self: &Self, pid: PatternID) -> Option<StateID>` - Return the state identifier of the initial anchored state for the given
- `fn byte_classes(self: &Self) -> &ByteClasses` - Get the byte classes for this NFA.
- `fn state(self: &Self, id: StateID) -> &State` - Return a reference to the NFA state corresponding to the given ID.
- `fn states(self: &Self) -> &[State]` - Returns a slice of all states in this NFA.
- `fn group_info(self: &Self) -> &GroupInfo` - Returns the capturing group info for this NFA.
- `fn has_capture(self: &Self) -> bool` - Returns true if and only if this NFA has at least one
- `fn has_empty(self: &Self) -> bool` - Returns true if and only if this NFA can match the empty string.
- `fn is_utf8(self: &Self) -> bool` - Whether UTF-8 mode is enabled for this NFA or not.
- `fn is_reverse(self: &Self) -> bool` - Returns true when this NFA is meant to be matched in reverse.
- `fn is_always_start_anchored(self: &Self) -> bool` - Returns true if and only if all starting states for this NFA correspond
- `fn look_matcher(self: &Self) -> &LookMatcher` - Returns the look-around matcher associated with this NFA.
- `fn look_set_any(self: &Self) -> LookSet` - Returns the union of all look-around assertions used throughout this
- `fn look_set_prefix_any(self: &Self) -> LookSet` - Returns the union of all prefix look-around assertions for every
- `fn memory_usage(self: &Self) -> usize` - Returns the memory usage, in bytes, of this NFA.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## regex_automata::nfa::thompson::nfa::PatternIter

*Struct*

An iterator over all pattern IDs in an NFA.

This iterator is created by [`NFA::patterns`].

The lifetime parameter `'a` refers to the lifetime of the NFA from which
this pattern iterator was created.

**Generic Parameters:**
- 'a

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<PatternID>`



## regex_automata::nfa::thompson::nfa::SparseTransitions

*Struct*

A sequence of transitions used to represent a sparse state.

This is the primary representation of a [`Sparse`](State::Sparse) state.
It corresponds to a sorted sequence of transitions with non-overlapping
byte ranges. If the byte at the current position in the haystack matches
one of the byte ranges, then the finite state machine should take the
corresponding transition.

**Fields:**
- `transitions: alloc::boxed::Box<[Transition]>` - The sorted sequence of non-overlapping transitions.

**Methods:**

- `fn matches(self: &Self, haystack: &[u8], at: usize) -> Option<StateID>` - This follows the matching transition for a particular byte.
- `fn matches_byte(self: &Self, byte: u8) -> Option<StateID>` - This follows the matching transition for a particular byte.

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## regex_automata::nfa::thompson::nfa::State

*Enum*

A state in an NFA.

In theory, it can help to conceptualize an `NFA` as a graph consisting of
`State`s. Each `State` contains its complete set of outgoing transitions.

In practice, it can help to conceptualize an `NFA` as a sequence of
instructions for a virtual machine. Each `State` says what to do and where
to go next.

Strictly speaking, the practical interpretation is the most correct one,
because of the [`Capture`](State::Capture) state. Namely, a `Capture`
state always forwards execution to another state unconditionally. Its only
purpose is to cause a side effect: the recording of the current input
position at a particular location in memory. In this sense, an `NFA`
has more power than a theoretical non-deterministic finite automaton.

For most uses of this crate, it is likely that one may never even need to
be aware of this type at all. The main use cases for looking at `State`s
directly are if you need to write your own search implementation or if you
need to do some kind of analysis on the NFA.

**Variants:**
- `ByteRange{ trans: Transition }` - A state with a single transition that can only be taken if the current
- `Sparse(SparseTransitions)` - A state with possibly many transitions represented in a sparse fashion.
- `Dense(DenseTransitions)` - A dense representation of a state with multiple transitions.
- `Look{ look: crate::Look, next: crate::StateID }` - A conditional epsilon transition satisfied via some sort of
- `Union{ alternates: alloc::boxed::Box<[crate::StateID]> }` - An alternation such that there exists an epsilon transition to all
- `BinaryUnion{ alt1: crate::StateID, alt2: crate::StateID }` - An alternation such that there exists precisely two unconditional
- `Capture{ next: crate::StateID, pattern_id: crate::PatternID, group_index: crate::SmallIndex, slot: crate::SmallIndex }` - An empty state that records a capture location.
- `Fail` - A state that cannot be transitioned out of. This is useful for cases
- `Match{ pattern_id: crate::PatternID }` - A match state. There is at least one such occurrence of this state for

**Methods:**

- `fn is_epsilon(self: &Self) -> bool` - Returns true if and only if this state contains one or more epsilon

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## regex_automata::nfa::thompson::nfa::Transition

*Struct*

A single transition to another state.

This transition may only be followed if the current byte in the haystack
falls in the inclusive range of bytes specified.

**Fields:**
- `start: u8` - The inclusive start of the byte range.
- `end: u8` - The inclusive end of the byte range.
- `next: crate::StateID` - The identifier of the state to transition to.

**Methods:**

- `fn matches(self: &Self, haystack: &[u8], at: usize) -> bool` - Returns true if the position `at` in `haystack` falls in this
- `fn matches_unit(self: &Self, unit: alphabet::Unit) -> bool` - Returns true if the given alphabet unit falls in this transition's
- `fn matches_byte(self: &Self, byte: u8) -> bool` - Returns true if the given byte falls in this transition's range of

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



