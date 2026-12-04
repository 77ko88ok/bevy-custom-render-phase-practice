**regex_automata > dfa > dense**

# Module: dfa::dense

## Contents

**Structs**

- [`BuildError`](#builderror) - An error that occurred during the construction of a DFA.
- [`Builder`](#builder) - A builder for constructing a deterministic finite automaton from regular
- [`Config`](#config) - The configuration used for compiling a dense DFA.
- [`DFA`](#dfa) - A dense table-based deterministic finite automaton (DFA).

---

## regex_automata::dfa::dense::BuildError

*Struct*

An error that occurred during the construction of a DFA.

This error does not provide many introspection capabilities. There are
generally only two things you can do with it:

* Obtain a human readable message via its `std::fmt::Display` impl.
* Access an underlying [`nfa::thompson::BuildError`](thompson::BuildError)
type from its `source` method via the `std::error::Error` trait. This error
only occurs when using convenience routines for building a DFA directly
from a pattern string.

When the `std` feature is enabled, this implements the `std::error::Error`
trait.

**Methods:**

- `fn is_size_limit_exceeded(self: &Self) -> bool` - Returns true if and only if this error corresponds to an error with DFA

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> Option<&dyn std::error::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## regex_automata::dfa::dense::Builder

*Struct*

A builder for constructing a deterministic finite automaton from regular
expressions.

This builder provides two main things:

1. It provides a few different `build` routines for actually constructing
a DFA from different kinds of inputs. The most convenient is
[`Builder::build`], which builds a DFA directly from a pattern string. The
most flexible is [`Builder::build_from_nfa`], which builds a DFA straight
from an NFA.
2. The builder permits configuring a number of things.
[`Builder::configure`] is used with [`Config`] to configure aspects of
the DFA and the construction process itself. [`Builder::syntax`] and
[`Builder::thompson`] permit configuring the regex parser and Thompson NFA
construction, respectively. The syntax and thompson configurations only
apply when building from a pattern string.

This builder always constructs a *single* DFA. As such, this builder
can only be used to construct regexes that either detect the presence
of a match or find the end location of a match. A single DFA cannot
produce both the start and end of a match. For that information, use a
[`Regex`](crate::dfa::regex::Regex), which can be similarly configured
using [`regex::Builder`](crate::dfa::regex::Builder). The main reason to
use a DFA directly is if the end location of a match is enough for your use
case. Namely, a `Regex` will construct two DFAs instead of one, since a
second reverse DFA is needed to find the start of a match.

Note that if one wants to build a sparse DFA, you must first build a dense
DFA and convert that to a sparse DFA. There is no way to build a sparse
DFA without first building a dense DFA.

# Example

This example shows how to build a minimized DFA that completely disables
Unicode. That is:

* Things such as `\w`, `.` and `\b` are no longer Unicode-aware. `\w`
  and `\b` are ASCII-only while `.` matches any byte except for `\n`
  (instead of any UTF-8 encoding of a Unicode scalar value except for
  `\n`). Things that are Unicode only, such as `\pL`, are not allowed.
* The pattern itself is permitted to match invalid UTF-8. For example,
  things like `[^a]` that match any byte except for `a` are permitted.

```
use regex_automata::{
    dfa::{Automaton, dense},
    util::syntax,
    HalfMatch, Input,
};

let dfa = dense::Builder::new()
    .configure(dense::Config::new().minimize(false))
    .syntax(syntax::Config::new().unicode(false).utf8(false))
    .build(r"foo[^b]ar.*")?;

let haystack = b"\xFEfoo\xFFar\xE2\x98\xFF\n";
let expected = Some(HalfMatch::must(0, 10));
let got = dfa.try_search_fwd(&Input::new(haystack))?;
assert_eq!(expected, got);

# Ok::<(), Box<dyn std::error::Error>>(())
```

**Methods:**

- `fn new() -> Builder` - Create a new dense DFA builder with the default configuration.
- `fn build(self: &Self, pattern: &str) -> Result<DFA<alloc::vec::Vec<u32>>, BuildError>` - Build a DFA from the given pattern.
- `fn build_many<P>(self: &Self, patterns: &[P]) -> Result<DFA<alloc::vec::Vec<u32>>, BuildError>` - Build a DFA from the given patterns.
- `fn build_from_nfa(self: &Self, nfa: &thompson::NFA) -> Result<DFA<alloc::vec::Vec<u32>>, BuildError>` - Build a DFA from the given NFA.
- `fn configure(self: & mut Self, config: Config) -> & mut Builder` - Apply the given dense DFA configuration options to this builder.
- `fn syntax(self: & mut Self, config: crate::util::syntax::Config) -> & mut Builder` - Set the syntax configuration for this builder using
- `fn thompson(self: & mut Self, config: thompson::Config) -> & mut Builder` - Set the Thompson NFA configuration for this builder using

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Builder`



## regex_automata::dfa::dense::Config

*Struct*

The configuration used for compiling a dense DFA.

As a convenience, [`DFA::config`] is an alias for [`Config::new`]. The
advantage of the former is that it often lets you avoid importing the
`Config` type directly.

A dense DFA configuration is a simple data object that is typically used
with [`dense::Builder::configure`](self::Builder::configure).

The default configuration guarantees that a search will never return
a "quit" error, although it is possible for a search to fail if
[`Config::starts_for_each_pattern`] wasn't enabled (which it is
not by default) and an [`Anchored::Pattern`] mode is requested via
[`Input`](crate::Input).

**Methods:**

- `fn new() -> Config` - Return a new default dense DFA compiler configuration.
- `fn accelerate(self: Self, yes: bool) -> Config` - Enable state acceleration.
- `fn prefilter(self: Self, pre: Option<Prefilter>) -> Config` - Set a prefilter to be used whenever a start state is entered.
- `fn minimize(self: Self, yes: bool) -> Config` - Minimize the DFA.
- `fn match_kind(self: Self, kind: MatchKind) -> Config` - Set the desired match semantics.
- `fn start_kind(self: Self, kind: StartKind) -> Config` - The type of starting state configuration to use for a DFA.
- `fn starts_for_each_pattern(self: Self, yes: bool) -> Config` - Whether to compile a separate start state for each pattern in the
- `fn byte_classes(self: Self, yes: bool) -> Config` - Whether to attempt to shrink the size of the DFA's alphabet or not.
- `fn unicode_word_boundary(self: Self, yes: bool) -> Config` - Heuristically enable Unicode word boundaries.
- `fn quit(self: Self, byte: u8, yes: bool) -> Config` - Add a "quit" byte to the DFA.
- `fn specialize_start_states(self: Self, yes: bool) -> Config` - Enable specializing start states in the DFA.
- `fn dfa_size_limit(self: Self, bytes: Option<usize>) -> Config` - Set a size limit on the total heap used by a DFA.
- `fn determinize_size_limit(self: Self, bytes: Option<usize>) -> Config` - Set a size limit on the total heap used by determinization.
- `fn get_accelerate(self: &Self) -> bool` - Returns whether this configuration has enabled simple state
- `fn get_prefilter(self: &Self) -> Option<&Prefilter>` - Returns the prefilter attached to this configuration, if any.
- `fn get_minimize(self: &Self) -> bool` - Returns whether this configuration has enabled the expensive process
- `fn get_match_kind(self: &Self) -> MatchKind` - Returns the match semantics set in this configuration.
- `fn get_starts(self: &Self) -> StartKind` - Returns the starting state configuration for a DFA.
- `fn get_starts_for_each_pattern(self: &Self) -> bool` - Returns whether this configuration has enabled anchored starting states
- `fn get_byte_classes(self: &Self) -> bool` - Returns whether this configuration has enabled byte classes or not.
- `fn get_unicode_word_boundary(self: &Self) -> bool` - Returns whether this configuration has enabled heuristic Unicode word
- `fn get_quit(self: &Self, byte: u8) -> bool` - Returns whether this configuration will instruct the DFA to enter a
- `fn get_specialize_start_states(self: &Self) -> bool` - Returns whether this configuration will instruct the DFA to
- `fn get_dfa_size_limit(self: &Self) -> Option<usize>` - Returns the DFA size limit of this configuration if one was set.
- `fn get_determinize_size_limit(self: &Self) -> Option<usize>` - Returns the determinization size limit of this configuration if one

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



## regex_automata::dfa::dense::DFA

*Struct*

A dense table-based deterministic finite automaton (DFA).

All dense DFAs have one or more start states, zero or more match states
and a transition table that maps the current state and the current byte
of input to the next state. A DFA can use this information to implement
fast searching. In particular, the use of a dense DFA generally makes the
trade off that match speed is the most valuable characteristic, even if
building the DFA may take significant time *and* space. (More concretely,
building a DFA takes time and space that is exponential in the size of the
pattern in the worst case.) As such, the processing of every byte of input
is done with a small constant number of operations that does not vary with
the pattern, its size or the size of the alphabet. If your needs don't line
up with this trade off, then a dense DFA may not be an adequate solution to
your problem.

In contrast, a [`sparse::DFA`] makes the opposite
trade off: it uses less space but will execute a variable number of
instructions per byte at match time, which makes it slower for matching.
(Note that space usage is still exponential in the size of the pattern in
the worst case.)

A DFA can be built using the default configuration via the
[`DFA::new`] constructor. Otherwise, one can
configure various aspects via [`dense::Builder`](Builder).

A single DFA fundamentally supports the following operations:

1. Detection of a match.
2. Location of the end of a match.
3. In the case of a DFA with multiple patterns, which pattern matched is
   reported as well.

A notable absence from the above list of capabilities is the location of
the *start* of a match. In order to provide both the start and end of
a match, *two* DFAs are required. This functionality is provided by a
[`Regex`](crate::dfa::regex::Regex).

# Type parameters

A `DFA` has one type parameter, `T`, which is used to represent state IDs,
pattern IDs and accelerators. `T` is typically a `Vec<u32>` or a `&[u32]`.

# The `Automaton` trait

This type implements the [`Automaton`] trait, which means it can be used
for searching. For example:

```
use regex_automata::{dfa::{Automaton, dense::DFA}, HalfMatch, Input};

let dfa = DFA::new("foo[0-9]+")?;
let expected = HalfMatch::must(0, 8);
assert_eq!(Some(expected), dfa.try_search_fwd(&Input::new("foo12345"))?);
# Ok::<(), Box<dyn std::error::Error>>(())
```

**Generic Parameters:**
- T

**Methods:**

- `fn to_sparse(self: &Self) -> Result<sparse::DFA<Vec<u8>>, BuildError>` - Convert this dense DFA to a sparse DFA.
- `fn to_bytes_little_endian(self: &Self) -> (Vec<u8>, usize)` - Serialize this DFA as raw bytes to a `Vec<u8>` in little endian
- `fn to_bytes_big_endian(self: &Self) -> (Vec<u8>, usize)` - Serialize this DFA as raw bytes to a `Vec<u8>` in big endian
- `fn to_bytes_native_endian(self: &Self) -> (Vec<u8>, usize)` - Serialize this DFA as raw bytes to a `Vec<u8>` in native endian
- `fn write_to_little_endian(self: &Self, dst: & mut [u8]) -> Result<usize, SerializeError>` - Serialize this DFA as raw bytes to the given slice, in little endian
- `fn write_to_big_endian(self: &Self, dst: & mut [u8]) -> Result<usize, SerializeError>` - Serialize this DFA as raw bytes to the given slice, in big endian
- `fn write_to_native_endian(self: &Self, dst: & mut [u8]) -> Result<usize, SerializeError>` - Serialize this DFA as raw bytes to the given slice, in native endian
- `fn write_to_len(self: &Self) -> usize` - Return the total number of bytes required to serialize this DFA.
- `fn config() -> Config` - Return a new default dense DFA compiler configuration.
- `fn builder() -> Builder` - Create a new dense DFA builder with the default configuration.
- `fn set_prefilter(self: & mut Self, prefilter: Option<Prefilter>)` - Set or unset the prefilter attached to this DFA.
- `fn new(pattern: &str) -> Result<DFA<alloc::vec::Vec<u32>>, BuildError>` - Parse the given regular expression using a default configuration and
- `fn new_many<P>(patterns: &[P]) -> Result<DFA<alloc::vec::Vec<u32>>, BuildError>` - Parse the given regular expressions using a default configuration and
- `fn always_match() -> Result<DFA<alloc::vec::Vec<u32>>, BuildError>` - Create a new DFA that matches every input.
- `fn never_match() -> Result<DFA<alloc::vec::Vec<u32>>, BuildError>` - Create a new DFA that never matches any input.
- `fn from_bytes(slice: &'a [u8]) -> Result<(DFA<&'a [u32]>, usize), DeserializeError>` - Safely deserialize a DFA with a specific state identifier
- `fn from_bytes_unchecked(slice: &'a [u8]) -> Result<(DFA<&'a [u32]>, usize), DeserializeError>` - Deserialize a DFA with a specific state identifier representation in
- `fn as_ref(self: &Self) -> DFA<&[u32]>` - Cheaply return a borrowed version of this dense DFA. Specifically,
- `fn to_owned(self: &Self) -> DFA<alloc::vec::Vec<u32>>` - Return an owned version of this sparse DFA. Specifically, the DFA
- `fn start_kind(self: &Self) -> StartKind` - Returns the starting state configuration for this DFA.
- `fn starts_for_each_pattern(self: &Self) -> bool` - Returns true only if this DFA has starting states for each pattern.
- `fn byte_classes(self: &Self) -> &ByteClasses` - Returns the equivalence classes that make up the alphabet for this DFA.
- `fn alphabet_len(self: &Self) -> usize` - Returns the total number of elements in the alphabet for this DFA.
- `fn stride2(self: &Self) -> usize` - Returns the total stride for every state in this DFA, expressed as the
- `fn stride(self: &Self) -> usize` - Returns the total stride for every state in this DFA. This corresponds
- `fn memory_usage(self: &Self) -> usize` - Returns the memory usage, in bytes, of this DFA.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Automaton**
  - `fn is_special_state(self: &Self, id: StateID) -> bool`
  - `fn is_dead_state(self: &Self, id: StateID) -> bool`
  - `fn is_quit_state(self: &Self, id: StateID) -> bool`
  - `fn is_match_state(self: &Self, id: StateID) -> bool`
  - `fn is_start_state(self: &Self, id: StateID) -> bool`
  - `fn is_accel_state(self: &Self, id: StateID) -> bool`
  - `fn next_state(self: &Self, current: StateID, input: u8) -> StateID`
  - `fn next_state_unchecked(self: &Self, current: StateID, byte: u8) -> StateID`
  - `fn next_eoi_state(self: &Self, current: StateID) -> StateID`
  - `fn pattern_len(self: &Self) -> usize`
  - `fn match_len(self: &Self, id: StateID) -> usize`
  - `fn match_pattern(self: &Self, id: StateID, match_index: usize) -> PatternID`
  - `fn has_empty(self: &Self) -> bool`
  - `fn is_utf8(self: &Self) -> bool`
  - `fn is_always_start_anchored(self: &Self) -> bool`
  - `fn start_state(self: &Self, config: &start::Config) -> Result<StateID, StartError>`
  - `fn universal_start_state(self: &Self, mode: Anchored) -> Option<StateID>`
  - `fn accelerator(self: &Self, id: StateID) -> &[u8]`
  - `fn get_prefilter(self: &Self) -> Option<&Prefilter>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



