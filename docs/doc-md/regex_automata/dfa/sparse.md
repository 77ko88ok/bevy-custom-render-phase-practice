**regex_automata > dfa > sparse**

# Module: dfa::sparse

## Contents

**Structs**

- [`DFA`](#dfa) - A sparse deterministic finite automaton (DFA) with variable sized states.

---

## regex_automata::dfa::sparse::DFA

*Struct*

A sparse deterministic finite automaton (DFA) with variable sized states.

In contrast to a [dense::DFA], a sparse DFA uses a more space efficient
representation for its transitions. Consequently, sparse DFAs may use much
less memory than dense DFAs, but this comes at a price. In particular,
reading the more space efficient transitions takes more work, and
consequently, searching using a sparse DFA is typically slower than a dense
DFA.

A sparse DFA can be built using the default configuration via the
[`DFA::new`] constructor. Otherwise, one can configure various aspects of a
dense DFA via [`dense::Builder`], and then convert a dense DFA to a sparse
DFA using [`dense::DFA::to_sparse`].

In general, a sparse DFA supports all the same search operations as a dense
DFA.

Making the choice between a dense and sparse DFA depends on your specific
work load. If you can sacrifice a bit of search time performance, then a
sparse DFA might be the best choice. In particular, while sparse DFAs are
probably always slower than dense DFAs, you may find that they are easily
fast enough for your purposes!

# Type parameters

A `DFA` has one type parameter, `T`, which is used to represent the parts
of a sparse DFA. `T` is typically a `Vec<u8>` or a `&[u8]`.

# The `Automaton` trait

This type implements the [`Automaton`] trait, which means it can be used
for searching. For example:

```
use regex_automata::{dfa::{Automaton, sparse::DFA}, HalfMatch, Input};

let dfa = DFA::new("foo[0-9]+")?;
let expected = Some(HalfMatch::must(0, 8));
assert_eq!(expected, dfa.try_search_fwd(&Input::new("foo12345"))?);
# Ok::<(), Box<dyn std::error::Error>>(())
```

**Generic Parameters:**
- T

**Methods:**

- `fn as_ref<'a>(self: &'a Self) -> DFA<&'a [u8]>` - Cheaply return a borrowed version of this sparse DFA. Specifically, the
- `fn to_owned(self: &Self) -> DFA<alloc::vec::Vec<u8>>` - Return an owned version of this sparse DFA. Specifically, the DFA
- `fn start_kind(self: &Self) -> StartKind` - Returns the starting state configuration for this DFA.
- `fn starts_for_each_pattern(self: &Self) -> bool` - Returns true only if this DFA has starting states for each pattern.
- `fn byte_classes(self: &Self) -> &ByteClasses` - Returns the equivalence classes that make up the alphabet for this DFA.
- `fn memory_usage(self: &Self) -> usize` - Returns the memory usage, in bytes, of this DFA.
- `fn from_bytes(slice: &'a [u8]) -> Result<(DFA<&'a [u8]>, usize), DeserializeError>` - Safely deserialize a sparse DFA with a specific state identifier
- `fn from_bytes_unchecked(slice: &'a [u8]) -> Result<(DFA<&'a [u8]>, usize), DeserializeError>` - Deserialize a DFA with a specific state identifier representation in
- `fn new(pattern: &str) -> Result<DFA<Vec<u8>>, BuildError>` - Parse the given regular expression using a default configuration and
- `fn new_many<P>(patterns: &[P]) -> Result<DFA<Vec<u8>>, BuildError>` - Parse the given regular expressions using a default configuration and
- `fn always_match() -> Result<DFA<Vec<u8>>, BuildError>` - Create a new DFA that matches every input.
- `fn never_match() -> Result<DFA<Vec<u8>>, BuildError>` - Create a new sparse DFA that never matches any input.
- `fn to_bytes_little_endian(self: &Self) -> Vec<u8>` - Serialize this DFA as raw bytes to a `Vec<u8>` in little endian
- `fn to_bytes_big_endian(self: &Self) -> Vec<u8>` - Serialize this DFA as raw bytes to a `Vec<u8>` in big endian
- `fn to_bytes_native_endian(self: &Self) -> Vec<u8>` - Serialize this DFA as raw bytes to a `Vec<u8>` in native endian
- `fn write_to_little_endian(self: &Self, dst: & mut [u8]) -> Result<usize, SerializeError>` - Serialize this DFA as raw bytes to the given slice, in little endian
- `fn write_to_big_endian(self: &Self, dst: & mut [u8]) -> Result<usize, SerializeError>` - Serialize this DFA as raw bytes to the given slice, in big endian
- `fn write_to_native_endian(self: &Self, dst: & mut [u8]) -> Result<usize, SerializeError>` - Serialize this DFA as raw bytes to the given slice, in native endian
- `fn write_to_len(self: &Self) -> usize` - Return the total number of bytes required to serialize this DFA.
- `fn set_prefilter(self: & mut Self, prefilter: Option<Prefilter>)` - Set or unset the prefilter attached to this DFA.

**Trait Implementations:**

- **Automaton**
  - `fn is_special_state(self: &Self, id: StateID) -> bool`
  - `fn is_dead_state(self: &Self, id: StateID) -> bool`
  - `fn is_quit_state(self: &Self, id: StateID) -> bool`
  - `fn is_match_state(self: &Self, id: StateID) -> bool`
  - `fn is_start_state(self: &Self, id: StateID) -> bool`
  - `fn is_accel_state(self: &Self, id: StateID) -> bool`
  - `fn next_state(self: &Self, current: StateID, input: u8) -> StateID`
  - `fn next_state_unchecked(self: &Self, current: StateID, input: u8) -> StateID`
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
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



