**regex_automata > hybrid > dfa > DFA**

# Module: hybrid::dfa::DFA

## Contents

**Functions**

- [`builder`](#builder) - Return a builder for configuring the construction of a `Regex`.
- [`config`](#config) - Return a default configuration for a `DFA`.
- [`create_cache`](#create_cache) - Create a new cache for this lazy DFA.
- [`match_len`](#match_len) - Returns the total number of patterns that match in this state.
- [`match_pattern`](#match_pattern) - Returns the pattern ID corresponding to the given match index in the
- [`next_state`](#next_state) - Transitions from the current state to the next state, given the next
- [`next_state_untagged`](#next_state_untagged) - Transitions from the current state to the next state, given the next
- [`next_state_untagged_unchecked`](#next_state_untagged_unchecked) - Transitions from the current state to the next state, eliding bounds
- [`reset_cache`](#reset_cache) - Reset the given cache such that it can be used for searching with the
- [`start_state`](#start_state) - Return the ID of the start state for this lazy DFA for the given
- [`start_state_forward`](#start_state_forward) - Return the ID of the start state for this lazy DFA when executing a
- [`start_state_reverse`](#start_state_reverse) - Return the ID of the start state for this lazy DFA when executing a

---

## regex_automata::hybrid::dfa::DFA::builder

*Function*

Return a builder for configuring the construction of a `Regex`.

This is a convenience routine to avoid needing to import the
[`Builder`] type in common cases.

# Example

This example shows how to use the builder to disable UTF-8 mode
everywhere for lazy DFAs.

```
# if cfg!(miri) { return Ok(()); } // miri takes too long
use regex_automata::{hybrid::dfa::DFA, util::syntax, HalfMatch, Input};

let re = DFA::builder()
    .syntax(syntax::Config::new().utf8(false))
    .build(r"foo(?-u:[^b])ar.*")?;
let mut cache = re.create_cache();

let input = Input::new(b"\xFEfoo\xFFarzz\xE2\x98\xFF\n");
let expected = Some(HalfMatch::must(0, 9));
let got = re.try_search_fwd(&mut cache, &input)?;
assert_eq!(expected, got);

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn builder() -> Builder
```



## regex_automata::hybrid::dfa::DFA::config

*Function*

Return a default configuration for a `DFA`.

This is a convenience routine to avoid needing to import the [`Config`]
type when customizing the construction of a lazy DFA.

# Example

This example shows how to build a lazy DFA that heuristically supports
Unicode word boundaries.

```
# if cfg!(miri) { return Ok(()); } // miri takes too long
use regex_automata::{hybrid::dfa::DFA, HalfMatch, MatchError, Input};

let re = DFA::builder()
    .configure(DFA::config().unicode_word_boundary(true))
    .build(r"\b\w+\b")?;
let mut cache = re.create_cache();

// Since our haystack is all ASCII, the DFA search sees then and knows
// it is legal to interpret Unicode word boundaries as ASCII word
// boundaries.
let input = Input::new("!!foo!!");
let expected = HalfMatch::must(0, 5);
assert_eq!(Some(expected), re.try_search_fwd(&mut cache, &input)?);

// But if our haystack contains non-ASCII, then the search will fail
// with an error.
let input = Input::new("!!βββ!!");
let expected = MatchError::quit(b'\xCE', 2);
assert_eq!(Err(expected), re.try_search_fwd(&mut cache, &input));

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn config() -> Config
```



## regex_automata::hybrid::dfa::DFA::create_cache

*Function*

Create a new cache for this lazy DFA.

The cache returned should only be used for searches for this
lazy DFA. If you want to reuse the cache for another DFA, then
you must call [`Cache::reset`] with that DFA (or, equivalently,
[`DFA::reset_cache`]).

```rust
fn create_cache(self: &Self) -> Cache
```



## regex_automata::hybrid::dfa::DFA::match_len

*Function*

Returns the total number of patterns that match in this state.

If the lazy DFA was compiled with one pattern, then this must
necessarily always return `1` for all match states.

A lazy DFA guarantees that [`DFA::match_pattern`] can be called with
indices up to (but not including) the length returned by this routine
without panicking.

# Panics

If the given state is not a match state, then this may either panic
or return an incorrect result.

# Example

This example shows a simple instance of implementing overlapping
matches. In particular, it shows not only how to determine how many
patterns have matched in a particular state, but also how to access
which specific patterns have matched.

Notice that we must use [`MatchKind::All`] when building the DFA. If we
used [`MatchKind::LeftmostFirst`] instead, then the DFA would not be
constructed in a way that supports overlapping matches. (It would only
report a single pattern that matches at any particular point in time.)

Another thing to take note of is the patterns used and the order in
which the pattern IDs are reported. In the example below, pattern `3`
is yielded first. Why? Because it corresponds to the match that
appears first. Namely, the `@` symbol is part of `\S+` but not part
of any of the other patterns. Since the `\S+` pattern has a match that
starts to the left of any other pattern, its ID is returned before any
other.

```
# if cfg!(miri) { return Ok(()); } // miri takes too long
use regex_automata::{hybrid::dfa::DFA, Input, MatchKind};

let dfa = DFA::builder()
    .configure(DFA::config().match_kind(MatchKind::All))
    .build_many(&[
        r"\w+", r"[a-z]+", r"[A-Z]+", r"\S+",
    ])?;
let mut cache = dfa.create_cache();
let haystack = "@bar".as_bytes();

// The start state is determined by inspecting the position and the
// initial bytes of the haystack.
let mut sid = dfa.start_state_forward(
    &mut cache, &Input::new(haystack),
)?;
// Walk all the bytes in the haystack.
for &b in haystack {
    sid = dfa.next_state(&mut cache, sid, b)?;
}
sid = dfa.next_eoi_state(&mut cache, sid)?;

assert!(sid.is_match());
assert_eq!(dfa.match_len(&mut cache, sid), 3);
// The following calls are guaranteed to not panic since `match_len`
// returned `3` above.
assert_eq!(dfa.match_pattern(&mut cache, sid, 0).as_usize(), 3);
assert_eq!(dfa.match_pattern(&mut cache, sid, 1).as_usize(), 0);
assert_eq!(dfa.match_pattern(&mut cache, sid, 2).as_usize(), 1);

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn match_len(self: &Self, cache: &Cache, id: LazyStateID) -> usize
```



## regex_automata::hybrid::dfa::DFA::match_pattern

*Function*

Returns the pattern ID corresponding to the given match index in the
given state.

See [`DFA::match_len`] for an example of how to use this method
correctly. Note that if you know your lazy DFA is configured with a
single pattern, then this routine is never necessary since it will
always return a pattern ID of `0` for an index of `0` when `id`
corresponds to a match state.

Typically, this routine is used when implementing an overlapping
search, as the example for `DFA::match_len` does.

# Panics

If the state ID is not a match state or if the match index is out
of bounds for the given state, then this routine may either panic
or produce an incorrect result. If the state ID is correct and the
match index is correct, then this routine always produces a valid
`PatternID`.

```rust
fn match_pattern(self: &Self, cache: &Cache, id: LazyStateID, match_index: usize) -> PatternID
```



## regex_automata::hybrid::dfa::DFA::next_state

*Function*

Transitions from the current state to the next state, given the next
byte of input.

The given cache is used to either reuse pre-computed state
transitions, or to store this newly computed transition for future
reuse. Thus, this routine guarantees that it will never return a state
ID that has an "unknown" tag.

# State identifier validity

The only valid value for `current` is the lazy state ID returned
by the most recent call to `next_state`, `next_state_untagged`,
`next_state_untagged_unchecked`, `start_state_forward` or
`state_state_reverse` for the given `cache`. Any state ID returned from
prior calls to these routines (with the same `cache`) is considered
invalid (even if it gives an appearance of working). State IDs returned
from _any_ prior call for different `cache` values are also always
invalid.

The returned ID is always a valid ID when `current` refers to a valid
ID. Moreover, this routine is defined for all possible values of
`input`.

These validity rules are not checked, even in debug mode. Callers are
required to uphold these rules themselves.

Violating these state ID validity rules will not sacrifice memory
safety, but _may_ produce an incorrect result or a panic.

# Panics

If the given ID does not refer to a valid state, then this routine
may panic but it also may not panic and instead return an invalid or
incorrect ID.

# Example

This shows a simplistic example for walking a lazy DFA for a given
haystack by using the `next_state` method.

```
use regex_automata::{hybrid::dfa::DFA, Input};

let dfa = DFA::new(r"[a-z]+r")?;
let mut cache = dfa.create_cache();
let haystack = "bar".as_bytes();

// The start state is determined by inspecting the position and the
// initial bytes of the haystack.
let mut sid = dfa.start_state_forward(
    &mut cache, &Input::new(haystack),
)?;
// Walk all the bytes in the haystack.
for &b in haystack {
    sid = dfa.next_state(&mut cache, sid, b)?;
}
// Matches are always delayed by 1 byte, so we must explicitly walk the
// special "EOI" transition at the end of the search.
sid = dfa.next_eoi_state(&mut cache, sid)?;
assert!(sid.is_match());

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn next_state(self: &Self, cache: & mut Cache, current: LazyStateID, input: u8) -> Result<LazyStateID, CacheError>
```



## regex_automata::hybrid::dfa::DFA::next_state_untagged

*Function*

Transitions from the current state to the next state, given the next
byte of input and a state ID that is not tagged.

The only reason to use this routine is performance. In particular, the
`next_state` method needs to do some additional checks, among them is
to account for identifiers to states that are not yet computed. In
such a case, the transition is computed on the fly. However, if it is
known that the `current` state ID is untagged, then these checks can be
omitted.

Since this routine does not compute states on the fly, it does not
modify the cache and thus cannot return an error. Consequently, `cache`
does not need to be mutable and it is possible for this routine to
return a state ID corresponding to the special "unknown" state. In
this case, it is the caller's responsibility to use the prior state
ID and `input` with `next_state` in order to force the computation of
the unknown transition. Otherwise, trying to use the "unknown" state
ID will just result in transitioning back to itself, and thus never
terminating. (This is technically a special exemption to the state ID
validity rules, but is permissible since this routine is guaranteed to
never mutate the given `cache`, and thus the identifier is guaranteed
to remain valid.)

See [`LazyStateID`] for more details on what it means for a state ID
to be tagged. Also, see
[`next_state_untagged_unchecked`](DFA::next_state_untagged_unchecked)
for this same idea, but with bounds checks forcefully elided.

# State identifier validity

The only valid value for `current` is an **untagged** lazy
state ID returned by the most recent call to `next_state`,
`next_state_untagged`, `next_state_untagged_unchecked`,
`start_state_forward` or `state_state_reverse` for the given `cache`.
Any state ID returned from prior calls to these routines (with the
same `cache`) is considered invalid (even if it gives an appearance
of working). State IDs returned from _any_ prior call for different
`cache` values are also always invalid.

The returned ID is always a valid ID when `current` refers to a valid
ID, although it may be tagged. Moreover, this routine is defined for
all possible values of `input`.

Not all validity rules are checked, even in debug mode. Callers are
required to uphold these rules themselves.

Violating these state ID validity rules will not sacrifice memory
safety, but _may_ produce an incorrect result or a panic.

# Panics

If the given ID does not refer to a valid state, then this routine
may panic but it also may not panic and instead return an invalid or
incorrect ID.

# Example

This shows a simplistic example for walking a lazy DFA for a given
haystack by using the `next_state_untagged` method where possible.

```
use regex_automata::{hybrid::dfa::DFA, Input};

let dfa = DFA::new(r"[a-z]+r")?;
let mut cache = dfa.create_cache();
let haystack = "bar".as_bytes();

// The start state is determined by inspecting the position and the
// initial bytes of the haystack.
let mut sid = dfa.start_state_forward(
    &mut cache, &Input::new(haystack),
)?;
// Walk all the bytes in the haystack.
let mut at = 0;
while at < haystack.len() {
    if sid.is_tagged() {
        sid = dfa.next_state(&mut cache, sid, haystack[at])?;
    } else {
        let mut prev_sid = sid;
        // We attempt to chew through as much as we can while moving
        // through untagged state IDs. Thus, the transition function
        // does less work on average per byte. (Unrolling this loop
        // may help even more.)
        while at < haystack.len() {
            prev_sid = sid;
            sid = dfa.next_state_untagged(
                &mut cache, sid, haystack[at],
            );
            at += 1;
            if sid.is_tagged() {
                break;
            }
        }
        // We must ensure that we never proceed to the next iteration
        // with an unknown state ID. If we don't account for this
        // case, then search isn't guaranteed to terminate since all
        // transitions on unknown states loop back to itself.
        if sid.is_unknown() {
            sid = dfa.next_state(
                &mut cache, prev_sid, haystack[at - 1],
            )?;
        }
    }
}
// Matches are always delayed by 1 byte, so we must explicitly walk the
// special "EOI" transition at the end of the search.
sid = dfa.next_eoi_state(&mut cache, sid)?;
assert!(sid.is_match());

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn next_state_untagged(self: &Self, cache: &Cache, current: LazyStateID, input: u8) -> LazyStateID
```



## regex_automata::hybrid::dfa::DFA::next_state_untagged_unchecked

*Function*

Transitions from the current state to the next state, eliding bounds
checks, given the next byte of input and a state ID that is not tagged.

The only reason to use this routine is performance. In particular, the
`next_state` method needs to do some additional checks, among them is
to account for identifiers to states that are not yet computed. In
such a case, the transition is computed on the fly. However, if it is
known that the `current` state ID is untagged, then these checks can be
omitted.

Since this routine does not compute states on the fly, it does not
modify the cache and thus cannot return an error. Consequently, `cache`
does not need to be mutable and it is possible for this routine to
return a state ID corresponding to the special "unknown" state. In
this case, it is the caller's responsibility to use the prior state
ID and `input` with `next_state` in order to force the computation of
the unknown transition. Otherwise, trying to use the "unknown" state
ID will just result in transitioning back to itself, and thus never
terminating. (This is technically a special exemption to the state ID
validity rules, but is permissible since this routine is guaranteed to
never mutate the given `cache`, and thus the identifier is guaranteed
to remain valid.)

See [`LazyStateID`] for more details on what it means for a state ID
to be tagged. Also, see
[`next_state_untagged`](DFA::next_state_untagged)
for this same idea, but with memory safety guaranteed by retaining
bounds checks.

# State identifier validity

The only valid value for `current` is an **untagged** lazy
state ID returned by the most recent call to `next_state`,
`next_state_untagged`, `next_state_untagged_unchecked`,
`start_state_forward` or `state_state_reverse` for the given `cache`.
Any state ID returned from prior calls to these routines (with the
same `cache`) is considered invalid (even if it gives an appearance
of working). State IDs returned from _any_ prior call for different
`cache` values are also always invalid.

The returned ID is always a valid ID when `current` refers to a valid
ID, although it may be tagged. Moreover, this routine is defined for
all possible values of `input`.

Not all validity rules are checked, even in debug mode. Callers are
required to uphold these rules themselves.

Violating these state ID validity rules will not sacrifice memory
safety, but _may_ produce an incorrect result or a panic.

# Safety

Callers of this method must guarantee that `current` refers to a valid
state ID according to the rules described above. If `current` is not a
valid state ID for this automaton, then calling this routine may result
in undefined behavior.

If `current` is valid, then the ID returned is valid for all possible
values of `input`.

```rust
fn next_state_untagged_unchecked(self: &Self, cache: &Cache, current: LazyStateID, input: u8) -> LazyStateID
```



## regex_automata::hybrid::dfa::DFA::reset_cache

*Function*

Reset the given cache such that it can be used for searching with the
this lazy DFA (and only this DFA).

A cache reset permits reusing memory already allocated in this cache
with a different lazy DFA.

Resetting a cache sets its "clear count" to 0. This is relevant if the
lazy DFA has been configured to "give up" after it has cleared the
cache a certain number of times.

Any lazy state ID generated by the cache prior to resetting it is
invalid after the reset.

# Example

This shows how to re-purpose a cache for use with a different DFA.

```
# if cfg!(miri) { return Ok(()); } // miri takes too long
use regex_automata::{hybrid::dfa::DFA, HalfMatch, Input};

let dfa1 = DFA::new(r"\w")?;
let dfa2 = DFA::new(r"\W")?;

let mut cache = dfa1.create_cache();
assert_eq!(
    Some(HalfMatch::must(0, 2)),
    dfa1.try_search_fwd(&mut cache, &Input::new("Δ"))?,
);

// Using 'cache' with dfa2 is not allowed. It may result in panics or
// incorrect results. In order to re-purpose the cache, we must reset
// it with the DFA we'd like to use it with.
//
// Similarly, after this reset, using the cache with 'dfa1' is also not
// allowed.
dfa2.reset_cache(&mut cache);
assert_eq!(
    Some(HalfMatch::must(0, 3)),
    dfa2.try_search_fwd(&mut cache, &Input::new("☃"))?,
);

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn reset_cache(self: &Self, cache: & mut Cache)
```



## regex_automata::hybrid::dfa::DFA::start_state

*Function*

Return the ID of the start state for this lazy DFA for the given
starting configuration.

Unlike typical DFA implementations, the start state for DFAs in this
crate is dependent on a few different factors:

* The [`Anchored`] mode of the search. Unanchored, anchored and
anchored searches for a specific [`PatternID`] all use different start
states.
* Whether a "look-behind" byte exists. For example, the `^` anchor
matches if and only if there is no look-behind byte.
* The specific value of that look-behind byte. For example, a `(?m:^)`
assertion only matches when there is either no look-behind byte, or
when the look-behind byte is a line terminator.

The [starting configuration](start::Config) provides the above
information.

This routine can be used for either forward or reverse searches.
Although, as a convenience, if you have an [`Input`], then it
may be more succinct to use [`DFA::start_state_forward`] or
[`DFA::start_state_reverse`]. Note, for example, that the convenience
routines return a [`MatchError`] on failure where as this routine
returns a [`StartError`].

# Errors

This may return a [`StartError`] if the search needs to give up when
determining the start state (for example, if it sees a "quit" byte
or if the cache has become inefficient). This can also return an
error if the given configuration contains an unsupported [`Anchored`]
configuration.

```rust
fn start_state(self: &Self, cache: & mut Cache, config: &start::Config) -> Result<LazyStateID, StartError>
```



## regex_automata::hybrid::dfa::DFA::start_state_forward

*Function*

Return the ID of the start state for this lazy DFA when executing a
forward search.

This is a convenience routine for calling [`DFA::start_state`] that
converts the given [`Input`] to a [start configuration](start::Config).
Additionally, if an error occurs, it is converted from a [`StartError`]
to a [`MatchError`] using the offset information in the given
[`Input`].

# Errors

This may return a [`MatchError`] if the search needs to give up when
determining the start state (for example, if it sees a "quit" byte or
if the cache has become inefficient). This can also return an error if
the given `Input` contains an unsupported [`Anchored`] configuration.

```rust
fn start_state_forward(self: &Self, cache: & mut Cache, input: &Input) -> Result<LazyStateID, MatchError>
```



## regex_automata::hybrid::dfa::DFA::start_state_reverse

*Function*

Return the ID of the start state for this lazy DFA when executing a
reverse search.

This is a convenience routine for calling [`DFA::start_state`] that
converts the given [`Input`] to a [start configuration](start::Config).
Additionally, if an error occurs, it is converted from a [`StartError`]
to a [`MatchError`] using the offset information in the given
[`Input`].

# Errors

This may return a [`MatchError`] if the search needs to give up when
determining the start state (for example, if it sees a "quit" byte or
if the cache has become inefficient). This can also return an error if
the given `Input` contains an unsupported [`Anchored`] configuration.

```rust
fn start_state_reverse(self: &Self, cache: & mut Cache, input: &Input) -> Result<LazyStateID, MatchError>
```



