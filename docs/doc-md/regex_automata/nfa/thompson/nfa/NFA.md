**regex_automata > nfa > thompson > nfa > NFA**

# Module: nfa::thompson::nfa::NFA

## Contents

**Functions**

- [`group_info`](#group_info) - Returns the capturing group info for this NFA.
- [`is_reverse`](#is_reverse) - Returns true when this NFA is meant to be matched in reverse.
- [`look_set_any`](#look_set_any) - Returns the union of all look-around assertions used throughout this
- [`new_many`](#new_many) - Parse the given regular expressions using a default configuration and
- [`patterns`](#patterns) - Returns an iterator over all pattern identifiers in this NFA.
- [`start_anchored`](#start_anchored) - Return the state identifier of the initial anchored state of this NFA.
- [`state`](#state) - Return a reference to the NFA state corresponding to the given ID.
- [`states`](#states) - Returns a slice of all states in this NFA.

---

## regex_automata::nfa::thompson::nfa::NFA::group_info

*Function*

Returns the capturing group info for this NFA.

The [`GroupInfo`] provides a way to map to and from capture index
and capture name for each pattern. It also provides a mapping from
each of the capturing groups in every pattern to their corresponding
slot offsets encoded in [`State::Capture`] states.

Note that `GroupInfo` uses reference counting internally, such that
cloning a `GroupInfo` is very cheap.

# Example

This example shows how to get a list of all capture group names for
a particular pattern.

```
use regex_automata::{nfa::thompson::NFA, PatternID};

let nfa = NFA::new(r"(a)(?P<foo>b)(c)(d)(?P<bar>e)")?;
// The first is the implicit group that is always unnamed. The next
// 5 groups are the explicit groups found in the concrete syntax above.
let expected = vec![None, None, Some("foo"), None, None, Some("bar")];
let got: Vec<Option<&str>> =
    nfa.group_info().pattern_names(PatternID::ZERO).collect();
assert_eq!(expected, got);

// Using an invalid pattern ID will result in nothing yielded.
let got = nfa.group_info().pattern_names(PatternID::must(999)).count();
assert_eq!(0, got);

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn group_info(self: &Self) -> &GroupInfo
```



## regex_automata::nfa::thompson::nfa::NFA::is_reverse

*Function*

Returns true when this NFA is meant to be matched in reverse.

Generally speaking, when this is true, it means the NFA is supposed to
be used in conjunction with moving backwards through the haystack. That
is, from a higher memory address to a lower memory address.

It is often the case that lower level routines dealing with an NFA
don't need to care about whether it is "meant" to be matched in reverse
or not. However, there are some specific cases where it matters. For
example, the implementation of CRLF-aware `^` and `$` line anchors
needs to know whether the search is in the forward or reverse
direction. In the forward direction, neither `^` nor `$` should match
when a `\r` has been seen previously and a `\n` is next. However, in
the reverse direction, neither `^` nor `$` should match when a `\n`
has been seen previously and a `\r` is next. This fundamentally changes
how the state machine is constructed, and thus needs to be altered
based on the direction of the search.

This is automatically set when using a [`Compiler`] with a configuration
where [`Config::reverse`] is enabled. If you're building your own NFA
by hand via a [`Builder`]

```rust
fn is_reverse(self: &Self) -> bool
```



## regex_automata::nfa::thompson::nfa::NFA::look_set_any

*Function*

Returns the union of all look-around assertions used throughout this
NFA. When the returned set is empty, it implies that the NFA has no
look-around assertions and thus zero conditional epsilon transitions.

This is useful in some cases enabling optimizations. It is not
unusual, for example, for optimizations to be of the form, "for any
regex with zero conditional epsilon transitions, do ..." where "..."
is some kind of optimization.

This isn't only helpful for optimizations either. Sometimes look-around
assertions are difficult to support. For example, many of the DFAs in
this crate don't support Unicode word boundaries or handle them using
heuristics. Handling that correctly typically requires some kind of
cheap check of whether the NFA has a Unicode word boundary in the first
place.

# Example

This example shows how this routine varies based on the regex pattern:

```
use regex_automata::{nfa::thompson::NFA, util::look::Look};

// No look-around at all.
let nfa = NFA::new("a")?;
assert!(nfa.look_set_any().is_empty());

// When multiple patterns are present, since this returns the union,
// it will include look-around assertions that only appear in one
// pattern.
let nfa = NFA::new_many(&["a", "b", "a^b", "c"])?;
assert!(nfa.look_set_any().contains(Look::Start));

// Some groups of assertions have various shortcuts. For example:
let nfa = NFA::new(r"(?-u:\b)")?;
assert!(nfa.look_set_any().contains_word());
assert!(!nfa.look_set_any().contains_word_unicode());
assert!(nfa.look_set_any().contains_word_ascii());

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn look_set_any(self: &Self) -> LookSet
```



## regex_automata::nfa::thompson::nfa::NFA::new_many

*Function*

Parse the given regular expressions using a default configuration and
build a multi-NFA from them.

If you want a non-default configuration, then use the NFA
[`Compiler`] with a [`Config`].

# Example

```
use regex_automata::{nfa::thompson::pikevm::PikeVM, Match};

let re = PikeVM::new_many(&["[0-9]+", "[a-z]+"])?;
let (mut cache, mut caps) = (re.create_cache(), re.create_captures());

let expected = Some(Match::must(1, 0..3));
re.captures(&mut cache, b"foo12345bar", &mut caps);
assert_eq!(expected, caps.get_match());

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn new_many<P>(patterns: &[P]) -> Result<NFA, BuildError>
```



## regex_automata::nfa::thompson::nfa::NFA::patterns

*Function*

Returns an iterator over all pattern identifiers in this NFA.

Pattern IDs are allocated in sequential order starting from zero,
where the order corresponds to the order of patterns provided to the
[`NFA::new_many`] constructor.

# Example

```
use regex_automata::{nfa::thompson::NFA, PatternID};

let nfa = NFA::new_many(&["[0-9]+", "[a-z]+", "[A-Z]+"])?;
let pids: Vec<PatternID> = nfa.patterns().collect();
assert_eq!(pids, vec![
    PatternID::must(0),
    PatternID::must(1),
    PatternID::must(2),
]);

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn patterns(self: &Self) -> PatternIter
```



## regex_automata::nfa::thompson::nfa::NFA::start_anchored

*Function*

Return the state identifier of the initial anchored state of this NFA.

The returned identifier is guaranteed to be a valid index into the
slice returned by [`NFA::states`], and is also a valid argument to
[`NFA::state`].

# Example

This example shows a somewhat contrived example where we can easily
predict the anchored starting state.

```
use regex_automata::nfa::thompson::{NFA, State, WhichCaptures};

let nfa = NFA::compiler()
    .configure(NFA::config().which_captures(WhichCaptures::None))
    .build("a")?;
let state = nfa.state(nfa.start_anchored());
match *state {
    State::ByteRange { trans } => {
        assert_eq!(b'a', trans.start);
        assert_eq!(b'a', trans.end);
    }
    _ => unreachable!("unexpected state"),
}

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn start_anchored(self: &Self) -> StateID
```



## regex_automata::nfa::thompson::nfa::NFA::state

*Function*

Return a reference to the NFA state corresponding to the given ID.

This is a convenience routine for `nfa.states()[id]`.

# Panics

This panics when the given identifier does not reference a valid state.
That is, when `id.as_usize() >= nfa.states().len()`.

# Example

The anchored state for a pattern will typically correspond to a
capturing state for that pattern. (Although, this is not an API
guarantee!)

```
use regex_automata::{nfa::thompson::{NFA, State}, PatternID};

let nfa = NFA::new("a")?;
let state = nfa.state(nfa.start_pattern(PatternID::ZERO).unwrap());
match *state {
    State::Capture { slot, .. } => {
        assert_eq!(0, slot.as_usize());
    }
    _ => unreachable!("unexpected state"),
}

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn state(self: &Self, id: StateID) -> &State
```



## regex_automata::nfa::thompson::nfa::NFA::states

*Function*

Returns a slice of all states in this NFA.

The slice returned is indexed by `StateID`. This provides a convenient
way to access states while following transitions among those states.

# Example

This demonstrates that disabling UTF-8 mode can shrink the size of the
NFA considerably in some cases, especially when using Unicode character
classes.

```
# if cfg!(miri) { return Ok(()); } // miri takes too long
use regex_automata::nfa::thompson::NFA;

let nfa_unicode = NFA::new(r"\w")?;
let nfa_ascii = NFA::new(r"(?-u)\w")?;
// Yes, a factor of 45 difference. No lie.
assert!(40 * nfa_ascii.states().len() < nfa_unicode.states().len());

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn states(self: &Self) -> &[State]
```



