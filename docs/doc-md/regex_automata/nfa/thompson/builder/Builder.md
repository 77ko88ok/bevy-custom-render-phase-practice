**regex_automata > nfa > thompson > builder > Builder**

# Module: nfa::thompson::builder::Builder

## Contents

**Functions**

- [`add_capture_end`](#add_capture_end) - Add a "end capture" NFA state.
- [`add_capture_start`](#add_capture_start) - Add a "start capture" NFA state.
- [`add_empty`](#add_empty) - Add an "empty" NFA state.
- [`add_fail`](#add_fail) - Adds a "fail" NFA state.
- [`add_look`](#add_look) - Add a "look" NFA state.
- [`add_match`](#add_match) - Adds a "match" NFA state.
- [`add_range`](#add_range) - Add a "range" NFA state.
- [`add_sparse`](#add_sparse) - Add a "sparse" NFA state.
- [`add_union`](#add_union) - Add a "union" NFA state.
- [`add_union_reverse`](#add_union_reverse) - Add a "reverse union" NFA state.
- [`clear`](#clear) - Clear this builder.
- [`finish_pattern`](#finish_pattern) - Finish the assembly of a pattern in this NFA.
- [`patch`](#patch) - Add a transition from one state to another.
- [`set_look_matcher`](#set_look_matcher) - Sets the look-around matcher that should be used for the resulting NFA.
- [`set_reverse`](#set_reverse) - Sets whether the NFA produced by this builder should be matched in
- [`set_size_limit`](#set_size_limit) - Set the size limit on this builder.
- [`set_utf8`](#set_utf8) - Set whether the NFA produced by this builder should only match UTF-8.
- [`start_pattern`](#start_pattern) - Start the assembly of a pattern in this NFA.

---

## regex_automata::nfa::thompson::builder::Builder::add_capture_end

*Function*

Add a "end capture" NFA state.

A "end capture" NFA state corresponds to a state with exactly one
outgoing unconditional epsilon transition to another state. Unlike
"empty" states, a "end capture" state also carries with it an
instruction for saving the current position of input to a particular
location in memory. NFA simulations, like the Pike VM, may use this
information to report the match locations of capturing groups in a

Callers may provide a "dummy" state ID (typically [`StateID::ZERO`]),
and then change it later with [`patch`](Builder::patch).

Note that unlike `start_pattern`/`finish_pattern`, capturing start and
end states may be interleaved. Indeed, it is typical for many "start
capture" NFA states to appear before the first "end capture" state.

# Errors

This returns an error if the state identifier space is exhausted, or if
the configured heap size limit has been exceeded or if the given
capture index overflows `usize`.

While the above are the only conditions in which this routine can
currently return an error, it is possible to call this method with an
inputs that results in the final `build()` step failing to produce an
NFA. For example, if one adds two distinct capturing groups with the
same name, then that will result in `build()` failing with an error.

See the [`GroupInfo`](crate::util::captures::GroupInfo) type for
more information on what qualifies as valid capturing groups.

```rust
fn add_capture_end(self: & mut Self, next: StateID, group_index: u32) -> Result<StateID, BuildError>
```



## regex_automata::nfa::thompson::builder::Builder::add_capture_start

*Function*

Add a "start capture" NFA state.

A "start capture" NFA state corresponds to a state with exactly one
outgoing unconditional epsilon transition to another state. Unlike
"empty" states, a "start capture" state also carries with it an
instruction for saving the current position of input to a particular
location in memory. NFA simulations, like the Pike VM, may use this
information to report the match locations of capturing groups in a
regex pattern.

If the corresponding capturing group has a name, then callers should
include it here.

Callers may provide a "dummy" state ID (typically [`StateID::ZERO`]),
and then change it later with [`patch`](Builder::patch).

Note that unlike `start_pattern`/`finish_pattern`, capturing start and
end states may be interleaved. Indeed, it is typical for many "start
capture" NFA states to appear before the first "end capture" state.

# Errors

This returns an error if the state identifier space is exhausted, or if
the configured heap size limit has been exceeded or if the given
capture index overflows `usize`.

While the above are the only conditions in which this routine can
currently return an error, it is possible to call this method with an
inputs that results in the final `build()` step failing to produce an
NFA. For example, if one adds two distinct capturing groups with the
same name, then that will result in `build()` failing with an error.

See the [`GroupInfo`](crate::util::captures::GroupInfo) type for
more information on what qualifies as valid capturing groups.

# Example

This example shows that an error occurs when one tries to add multiple
capturing groups with the same name to the same pattern.

```
use regex_automata::{
    nfa::thompson::Builder,
    util::primitives::StateID,
};

let name = Some(std::sync::Arc::from("foo"));
let mut builder = Builder::new();
builder.start_pattern()?;
// 0th capture group should always be unnamed.
let start = builder.add_capture_start(StateID::ZERO, 0, None)?;
// OK
builder.add_capture_start(StateID::ZERO, 1, name.clone())?;
// This is not OK, but 'add_capture_start' still succeeds. We don't
// get an error until we call 'build' below. Without this call, the
// call to 'build' below would succeed.
builder.add_capture_start(StateID::ZERO, 2, name.clone())?;
// Finish our pattern so we can try to build the NFA.
builder.finish_pattern(start)?;
let result = builder.build(start, start);
assert!(result.is_err());

# Ok::<(), Box<dyn std::error::Error>>(())
```

However, adding multiple capturing groups with the same name to
distinct patterns is okay:

```
use std::sync::Arc;

use regex_automata::{
    nfa::thompson::{pikevm::PikeVM, Builder, Transition},
    util::{
        captures::Captures,
        primitives::{PatternID, StateID},
    },
    Span,
};

// Hand-compile the patterns '(?P<foo>[a-z])' and '(?P<foo>[A-Z])'.
let mut builder = Builder::new();
// We compile them to support an unanchored search, which requires
// adding an implicit '(?s-u:.)*?' prefix before adding either pattern.
let unanchored_prefix = builder.add_union_reverse(vec![])?;
let any = builder.add_range(Transition {
    start: b'\x00', end: b'\xFF', next: StateID::ZERO,
})?;
builder.patch(unanchored_prefix, any)?;
builder.patch(any, unanchored_prefix)?;

// Compile an alternation that permits matching multiple patterns.
let alt = builder.add_union(vec![])?;
builder.patch(unanchored_prefix, alt)?;

// Compile '(?P<foo>[a-z]+)'.
builder.start_pattern()?;
let start0 = builder.add_capture_start(StateID::ZERO, 0, None)?;
// N.B. 0th capture group must always be unnamed.
let foo_start0 = builder.add_capture_start(
    StateID::ZERO, 1, Some(Arc::from("foo")),
)?;
let lowercase = builder.add_range(Transition {
    start: b'a', end: b'z', next: StateID::ZERO,
})?;
let foo_end0 = builder.add_capture_end(StateID::ZERO, 1)?;
let end0 = builder.add_capture_end(StateID::ZERO, 0)?;
let match0 = builder.add_match()?;
builder.patch(start0, foo_start0)?;
builder.patch(foo_start0, lowercase)?;
builder.patch(lowercase, foo_end0)?;
builder.patch(foo_end0, end0)?;
builder.patch(end0, match0)?;
builder.finish_pattern(start0)?;

// Compile '(?P<foo>[A-Z]+)'.
builder.start_pattern()?;
let start1 = builder.add_capture_start(StateID::ZERO, 0, None)?;
// N.B. 0th capture group must always be unnamed.
let foo_start1 = builder.add_capture_start(
    StateID::ZERO, 1, Some(Arc::from("foo")),
)?;
let uppercase = builder.add_range(Transition {
    start: b'A', end: b'Z', next: StateID::ZERO,
})?;
let foo_end1 = builder.add_capture_end(StateID::ZERO, 1)?;
let end1 = builder.add_capture_end(StateID::ZERO, 0)?;
let match1 = builder.add_match()?;
builder.patch(start1, foo_start1)?;
builder.patch(foo_start1, uppercase)?;
builder.patch(uppercase, foo_end1)?;
builder.patch(foo_end1, end1)?;
builder.patch(end1, match1)?;
builder.finish_pattern(start1)?;

// Now add the patterns to our alternation that we started above.
builder.patch(alt, start0)?;
builder.patch(alt, start1)?;

// Finally build the NFA. The first argument is the anchored starting
// state (the pattern alternation) where as the second is the
// unanchored starting state (the unanchored prefix).
let nfa = builder.build(alt, unanchored_prefix)?;

// Now build a Pike VM from our NFA and access the 'foo' capture
// group regardless of which pattern matched, since it is defined
// for both patterns.
let vm = PikeVM::new_from_nfa(nfa)?;
let mut cache = vm.create_cache();
let caps: Vec<Captures> =
    vm.captures_iter(&mut cache, "0123aAaAA").collect();
assert_eq!(5, caps.len());

assert_eq!(Some(PatternID::must(0)), caps[0].pattern());
assert_eq!(Some(Span::from(4..5)), caps[0].get_group_by_name("foo"));

assert_eq!(Some(PatternID::must(1)), caps[1].pattern());
assert_eq!(Some(Span::from(5..6)), caps[1].get_group_by_name("foo"));

assert_eq!(Some(PatternID::must(0)), caps[2].pattern());
assert_eq!(Some(Span::from(6..7)), caps[2].get_group_by_name("foo"));

assert_eq!(Some(PatternID::must(1)), caps[3].pattern());
assert_eq!(Some(Span::from(7..8)), caps[3].get_group_by_name("foo"));

assert_eq!(Some(PatternID::must(1)), caps[4].pattern());
assert_eq!(Some(Span::from(8..9)), caps[4].get_group_by_name("foo"));

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn add_capture_start(self: & mut Self, next: StateID, group_index: u32, name: Option<Arc<str>>) -> Result<StateID, BuildError>
```



## regex_automata::nfa::thompson::builder::Builder::add_empty

*Function*

Add an "empty" NFA state.

An "empty" NFA state is a state with a single unconditional epsilon
transition to another NFA state. Such empty states are removed before
building the final [`NFA`] (which has no such "empty" states), but they
can be quite useful in the construction process of an NFA.

# Errors

This returns an error if the state identifier space is exhausted, or if
the configured heap size limit has been exceeded.

```rust
fn add_empty(self: & mut Self) -> Result<StateID, BuildError>
```



## regex_automata::nfa::thompson::builder::Builder::add_fail

*Function*

Adds a "fail" NFA state.

A "fail" state is simply a state that has no outgoing transitions. It
acts as a way to cause a search to stop without reporting a match.
For example, one way to represent an NFA with zero patterns is with a
single "fail" state.

# Errors

This returns an error if the state identifier space is exhausted, or if
the configured heap size limit has been exceeded.

```rust
fn add_fail(self: & mut Self) -> Result<StateID, BuildError>
```



## regex_automata::nfa::thompson::builder::Builder::add_look

*Function*

Add a "look" NFA state.

A "look" NFA state corresponds to a state with exactly one
*conditional* epsilon transition to another NFA state. Namely, it
represents one of a small set of simplistic look-around operators.

Callers may provide a "dummy" state ID (typically [`StateID::ZERO`]),
and then change it later with [`patch`](Builder::patch).

# Errors

This returns an error if the state identifier space is exhausted, or if
the configured heap size limit has been exceeded.

```rust
fn add_look(self: & mut Self, next: StateID, look: Look) -> Result<StateID, BuildError>
```



## regex_automata::nfa::thompson::builder::Builder::add_match

*Function*

Adds a "match" NFA state.

A "match" state has no outgoing transitions (just like a "fail"
state), but it has special significance in that if a search enters
this state, then a match has been found. The match state that is added
automatically has the current pattern ID associated with it. This is
used to report the matching pattern ID at search time.

# Errors

This returns an error if the state identifier space is exhausted, or if
the configured heap size limit has been exceeded.

# Panics

This must be called after a `start_pattern` call but before the
corresponding `finish_pattern` call. Otherwise, it panics.

```rust
fn add_match(self: & mut Self) -> Result<StateID, BuildError>
```



## regex_automata::nfa::thompson::builder::Builder::add_range

*Function*

Add a "range" NFA state.

A "range" NFA state is a state with one outgoing transition to another
state, where that transition may only be followed if the current input
byte falls between a range of bytes given.

# Errors

This returns an error if the state identifier space is exhausted, or if
the configured heap size limit has been exceeded.

```rust
fn add_range(self: & mut Self, trans: Transition) -> Result<StateID, BuildError>
```



## regex_automata::nfa::thompson::builder::Builder::add_sparse

*Function*

Add a "sparse" NFA state.

A "sparse" NFA state contains zero or more outgoing transitions, where
the transition to be followed (if any) is chosen based on whether the
current input byte falls in the range of one such transition. The
transitions given *must* be non-overlapping and in ascending order. (A
"sparse" state with no transitions is equivalent to a "fail" state.)

A "sparse" state is like adding a "union" state and pointing it at a
bunch of "range" states, except that the different alternates have
equal priority.

Note that a "sparse" state is the only state that cannot be patched.
This is because a "sparse" state has many transitions, each of which
may point to a different NFA state. Moreover, adding more such
transitions requires more than just an NFA state ID to point to. It
also requires a byte range. The `patch` routine does not support the
additional information required. Therefore, callers must ensure that
all outgoing transitions for this state are included when `add_sparse`
is called. There is no way to add more later.

# Errors

This returns an error if the state identifier space is exhausted, or if
the configured heap size limit has been exceeded.

# Panics

This routine _may_ panic if the transitions given overlap or are not
in ascending order.

```rust
fn add_sparse(self: & mut Self, transitions: Vec<Transition>) -> Result<StateID, BuildError>
```



## regex_automata::nfa::thompson::builder::Builder::add_union

*Function*

Add a "union" NFA state.

A "union" NFA state that contains zero or more unconditional epsilon
transitions to other NFA states. The order of these transitions
reflects a priority order where earlier transitions are preferred over
later transitions.

Callers may provide an empty set of alternates to this method call, and
then later add transitions via `patch`. At final build time, a "union"
state with no alternates is converted to a "fail" state, and a "union"
state with exactly one alternate is treated as if it were an "empty"
state.

# Errors

This returns an error if the state identifier space is exhausted, or if
the configured heap size limit has been exceeded.

```rust
fn add_union(self: & mut Self, alternates: Vec<StateID>) -> Result<StateID, BuildError>
```



## regex_automata::nfa::thompson::builder::Builder::add_union_reverse

*Function*

Add a "reverse union" NFA state.

A "reverse union" NFA state contains zero or more unconditional epsilon
transitions to other NFA states. The order of these transitions
reflects a priority order where later transitions are preferred
over earlier transitions. This is an inverted priority order when
compared to `add_union`. This is useful, for example, for implementing
non-greedy repetition operators.

Callers may provide an empty set of alternates to this method call, and
then later add transitions via `patch`. At final build time, a "reverse
union" state with no alternates is converted to a "fail" state, and a
"reverse union" state with exactly one alternate is treated as if it
were an "empty" state.

# Errors

This returns an error if the state identifier space is exhausted, or if
the configured heap size limit has been exceeded.

```rust
fn add_union_reverse(self: & mut Self, alternates: Vec<StateID>) -> Result<StateID, BuildError>
```



## regex_automata::nfa::thompson::builder::Builder::clear

*Function*

Clear this builder.

Clearing removes all state associated with building an NFA, but does
not reset configuration (such as size limits and whether the NFA
should only match UTF-8). After clearing, the builder can be reused to
assemble an entirely new NFA.

```rust
fn clear(self: & mut Self)
```



## regex_automata::nfa::thompson::builder::Builder::finish_pattern

*Function*

Finish the assembly of a pattern in this NFA.

Upon success, this returns the identifier for the new pattern.
Identifiers start at `0` and are incremented by 1 for each new
pattern. This is the same identifier returned by the corresponding
`start_pattern` call.

Note that `start_pattern` and `finish_pattern` pairs cannot be
interleaved or nested. A correct `finish_pattern` call _always_
corresponds to the most recently called `start_pattern` routine.

# Errors

This currently never returns an error, but this is subject to change.

# Panics

If this is called without a corresponding `start_pattern` call, then
this panics.

```rust
fn finish_pattern(self: & mut Self, start_id: StateID) -> Result<PatternID, BuildError>
```



## regex_automata::nfa::thompson::builder::Builder::patch

*Function*

Add a transition from one state to another.

This routine is called "patch" since it is very common to add the
states you want, typically with "dummy" state ID transitions, and then
"patch" in the real state IDs later. This is because you don't always
know all of the necessary state IDs to add because they might not
exist yet.

# Errors

This may error if patching leads to an increase in heap usage beyond
the configured size limit. Heap usage only grows when patching adds a
new transition (as in the case of a "union" state).

# Panics

This panics if `from` corresponds to a "sparse" state. When "sparse"
states are added, there is no way to patch them after-the-fact. (If you
have a use case where this would be helpful, please file an issue. It
will likely require a new API.)

```rust
fn patch(self: & mut Self, from: StateID, to: StateID) -> Result<(), BuildError>
```



## regex_automata::nfa::thompson::builder::Builder::set_look_matcher

*Function*

Sets the look-around matcher that should be used for the resulting NFA.

A look-around matcher can be used to configure how look-around
assertions are matched. For example, a matcher might carry
configuration that changes the line terminator used for `(?m:^)` and
`(?m:$)` assertions.

```rust
fn set_look_matcher(self: & mut Self, m: LookMatcher)
```



## regex_automata::nfa::thompson::builder::Builder::set_reverse

*Function*

Sets whether the NFA produced by this builder should be matched in
reverse or not. Generally speaking, when enabled, the NFA produced
should be matched by moving backwards through a haystack, from a higher
memory address to a lower memory address.

See also [`NFA::is_reverse`] for more details.

This is disabled by default, which means NFAs are by default matched
in the forward direction.

```rust
fn set_reverse(self: & mut Self, yes: bool)
```



## regex_automata::nfa::thompson::builder::Builder::set_size_limit

*Function*

Set the size limit on this builder.

Setting the size limit will also check whether the NFA built so far
fits within the given size limit. If it doesn't, then an error is
returned.

By default, there is no configured size limit.

```rust
fn set_size_limit(self: & mut Self, limit: Option<usize>) -> Result<(), BuildError>
```



## regex_automata::nfa::thompson::builder::Builder::set_utf8

*Function*

Set whether the NFA produced by this builder should only match UTF-8.

This should be set when both of the following are true:

1. The caller guarantees that the NFA created by this build will only
report non-empty matches with spans that are valid UTF-8.
2. The caller desires regex engines using this NFA to avoid reporting
empty matches with a span that splits a valid UTF-8 encoded codepoint.

Property (1) is not checked. Instead, this requires the caller to
promise that it is true. Property (2) corresponds to the behavior of
regex engines using the NFA created by this builder. Namely, there
is no way in the NFA's graph itself to say that empty matches found
by, for example, the regex `a*` will fall on valid UTF-8 boundaries.
Instead, this option is used to communicate the UTF-8 semantic to regex
engines that will typically implement it as a post-processing step by
filtering out empty matches that don't fall on UTF-8 boundaries.

If you're building an NFA from an HIR (and not using a
[`thompson::Compiler`](crate::nfa::thompson::Compiler)), then you can
use the [`syntax::Config::utf8`](crate::util::syntax::Config::utf8)
option to guarantee that if the HIR detects a non-empty match, then it
is guaranteed to be valid UTF-8.

Note that property (2) does *not* specify the behavior of executing
a search on a haystack that is not valid UTF-8. Therefore, if you're
*not* running this NFA on strings that are guaranteed to be valid
UTF-8, you almost certainly do not want to enable this option.
Similarly, if you are running the NFA on strings that *are* guaranteed
to be valid UTF-8, then you almost certainly want to enable this option
unless you can guarantee that your NFA will never produce a zero-width
match.

It is disabled by default.

```rust
fn set_utf8(self: & mut Self, yes: bool)
```



## regex_automata::nfa::thompson::builder::Builder::start_pattern

*Function*

Start the assembly of a pattern in this NFA.

Upon success, this returns the identifier for the new pattern.
Identifiers start at `0` and are incremented by 1 for each new pattern.

It is necessary to call this routine before adding capturing states.
Otherwise, any other NFA state may be added before starting a pattern.

# Errors

If the pattern identifier space is exhausted, then this returns an
error.

# Panics

If this is called while assembling another pattern (i.e., before
`finish_pattern` is called), then this panics.

```rust
fn start_pattern(self: & mut Self) -> Result<PatternID, BuildError>
```



