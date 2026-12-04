**regex_automata > hybrid > dfa > Config**

# Module: hybrid::dfa::Config

## Contents

**Functions**

- [`byte_classes`](#byte_classes) - Whether to attempt to shrink the size of the lazy DFA's alphabet or
- [`minimum_bytes_per_state`](#minimum_bytes_per_state) - Configure a lazy DFA search to quit only when its efficiency drops
- [`minimum_cache_clear_count`](#minimum_cache_clear_count) - Configure a lazy DFA search to quit after a certain number of cache
- [`new`](#new) - Return a new default lazy DFA builder configuration.
- [`prefilter`](#prefilter) - Set a prefilter to be used whenever a start state is entered.
- [`specialize_start_states`](#specialize_start_states) - Enable specializing start states in the lazy DFA.
- [`starts_for_each_pattern`](#starts_for_each_pattern) - Whether to compile a separate start state for each pattern in the
- [`unicode_word_boundary`](#unicode_word_boundary) - Heuristically enable Unicode word boundaries.

---

## regex_automata::hybrid::dfa::Config::byte_classes

*Function*

Whether to attempt to shrink the size of the lazy DFA's alphabet or
not.

This option is enabled by default and should never be disabled unless
one is debugging the lazy DFA.

When enabled, the lazy DFA will use a map from all possible bytes
to their corresponding equivalence class. Each equivalence class
represents a set of bytes that does not discriminate between a match
and a non-match in the DFA. For example, the pattern `[ab]+` has at
least two equivalence classes: a set containing `a` and `b` and a set
containing every byte except for `a` and `b`. `a` and `b` are in the
same equivalence classes because they never discriminate between a
match and a non-match.

The advantage of this map is that the size of the transition table
can be reduced drastically from `#states * 256 * sizeof(LazyStateID)`
to `#states * k * sizeof(LazyStateID)` where `k` is the number of
equivalence classes (rounded up to the nearest power of 2). As a
result, total space usage can decrease substantially. Moreover, since a
smaller alphabet is used, DFA compilation during search becomes faster
as well since it will potentially be able to reuse a single transition
for multiple bytes.

**WARNING:** This is only useful for debugging lazy DFAs. Disabling
this does not yield any speed advantages. Namely, even when this is
disabled, a byte class map is still used while searching. The only
difference is that every byte will be forced into its own distinct
equivalence class. This is useful for debugging the actual generated
transitions because it lets one see the transitions defined on actual
bytes instead of the equivalence classes.

```rust
fn byte_classes(self: Self, yes: bool) -> Config
```



## regex_automata::hybrid::dfa::Config::minimum_bytes_per_state

*Function*

Configure a lazy DFA search to quit only when its efficiency drops
below the given minimum.

The efficiency of the cache is determined by the number of DFA states
compiled per byte of haystack searched. For example, if the efficiency
is 2, then it means the lazy DFA is creating a new DFA state after
searching approximately 2 bytes in a haystack. Generally speaking, 2
is quite bad and it's likely that even a slower regex engine like the
[`PikeVM`](crate::nfa::thompson::pikevm::PikeVM) would be faster.

This has no effect if [`Config::minimum_cache_clear_count`] is not set.
Namely, this option only kicks in when the cache has been cleared more
than the minimum number. If no minimum is set, then the cache is simply
cleared whenever it fills up and it is impossible for the lazy DFA to
quit due to ineffective use of the cache.

In general, if one is setting [`Config::minimum_cache_clear_count`],
then one should probably also set this knob as well. The reason is
that the absolute number of times the cache is cleared is generally
not a great predictor of efficiency. For example, if a new DFA state
is created for every 1,000 bytes searched, then it wouldn't be hard
for the cache to get cleared more than `N` times and then cause the
lazy DFA to quit. But a new DFA state every 1,000 bytes is likely quite
good from a performance perspective, and it's likely that the lazy
DFA should continue searching, even if it requires clearing the cache
occasionally.

Finally, note that if you're implementing your own lazy DFA search
routine and also want this efficiency check to work correctly, then
you'll need to use the following routines to record search progress:

* Call [`Cache::search_start`] at the beginning of every search.
* Call [`Cache::search_update`] whenever [`DFA::next_state`] is
called.
* Call [`Cache::search_finish`] before completing a search. (It is
not strictly necessary to call this when an error is returned, as
`Cache::search_start` will automatically finish the previous search
for you. But calling it where possible before returning helps improve
the accuracy of how many bytes have actually been searched.)

```rust
fn minimum_bytes_per_state(self: Self, min: Option<usize>) -> Config
```



## regex_automata::hybrid::dfa::Config::minimum_cache_clear_count

*Function*

Configure a lazy DFA search to quit after a certain number of cache
clearings.

When a minimum is set, then a lazy DFA search will *possibly* "give
up" after the minimum number of cache clearings has occurred. This is
typically useful in scenarios where callers want to detect whether the
lazy DFA search is "efficient" or not. If the cache is cleared too many
times, this is a good indicator that it is not efficient, and thus, the
caller may wish to use some other regex engine.

Note that the number of times a cache is cleared is a property of
the cache itself. Thus, if a cache is used in a subsequent search
with a similarly configured lazy DFA, then it could cause the
search to "give up" if the cache needed to be cleared, depending
on its internal count and configured minimum. The cache clear
count can only be reset to `0` via [`DFA::reset_cache`] (or
[`Regex::reset_cache`](crate::hybrid::regex::Regex::reset_cache) if
you're using the `Regex` API).

By default, no minimum is configured. Thus, a lazy DFA search will
never give up due to cache clearings. If you do set this option, you
might consider also setting [`Config::minimum_bytes_per_state`] in
order for the lazy DFA to take efficiency into account before giving
up.

# Example

This example uses a somewhat pathological configuration to demonstrate
the _possible_ behavior of cache clearing and how it might result
in a search that returns an error.

It is important to note that the precise mechanics of how and when
a cache gets cleared is an implementation detail.

```
# if cfg!(miri) { return Ok(()); } // miri takes too long
use regex_automata::{hybrid::dfa::DFA, Input, MatchError, MatchErrorKind};

// This is a carefully chosen regex. The idea is to pick one
// that requires some decent number of states (hence the bounded
// repetition). But we specifically choose to create a class with an
// ASCII letter and a non-ASCII letter so that we can check that no new
// states are created once the cache is full. Namely, if we fill up the
// cache on a haystack of 'a's, then in order to match one 'β', a new
// state will need to be created since a 'β' is encoded with multiple
// bytes. Since there's no room for this state, the search should quit
// at the very first position.
let pattern = r"[aβ]{100}";
let dfa = DFA::builder()
    .configure(
        // Configure it so that we have the minimum cache capacity
        // possible. And that if any clearings occur, the search quits.
        DFA::config()
            .skip_cache_capacity_check(true)
            .cache_capacity(0)
            .minimum_cache_clear_count(Some(0)),
    )
    .build(pattern)?;
let mut cache = dfa.create_cache();

// Our search will give up before reaching the end!
let haystack = "a".repeat(101).into_bytes();
let result = dfa.try_search_fwd(&mut cache, &Input::new(&haystack));
assert!(matches!(
    *result.unwrap_err().kind(),
    MatchErrorKind::GaveUp { .. },
));

// Now that we know the cache is full, if we search a haystack that we
// know will require creating at least one new state, it should not
// be able to make much progress.
let haystack = "β".repeat(101).into_bytes();
let result = dfa.try_search_fwd(&mut cache, &Input::new(&haystack));
assert!(matches!(
    *result.unwrap_err().kind(),
    MatchErrorKind::GaveUp { .. },
));

// If we reset the cache, then we should be able to create more states
// and make more progress with searching for betas.
cache.reset(&dfa);
let haystack = "β".repeat(101).into_bytes();
let result = dfa.try_search_fwd(&mut cache, &Input::new(&haystack));
assert!(matches!(
    *result.unwrap_err().kind(),
    MatchErrorKind::GaveUp { .. },
));

// ... switching back to ASCII still makes progress since it just needs
// to set transitions on existing states!
let haystack = "a".repeat(101).into_bytes();
let result = dfa.try_search_fwd(&mut cache, &Input::new(&haystack));
assert!(matches!(
    *result.unwrap_err().kind(),
    MatchErrorKind::GaveUp { .. },
));

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn minimum_cache_clear_count(self: Self, min: Option<usize>) -> Config
```



## regex_automata::hybrid::dfa::Config::new

*Function*

Return a new default lazy DFA builder configuration.

```rust
fn new() -> Config
```



## regex_automata::hybrid::dfa::Config::prefilter

*Function*

Set a prefilter to be used whenever a start state is entered.

A [`Prefilter`] in this context is meant to accelerate searches by
looking for literal prefixes that every match for the corresponding
pattern (or patterns) must start with. Once a prefilter produces a
match, the underlying search routine continues on to try and confirm
the match.

Be warned that setting a prefilter does not guarantee that the search
will be faster. While it's usually a good bet, if the prefilter
produces a lot of false positive candidates (i.e., positions matched
by the prefilter but not by the regex), then the overall result can
be slower than if you had just executed the regex engine without any
prefilters.

Note that unless [`Config::specialize_start_states`] has been
explicitly set, then setting this will also enable (when `pre` is
`Some`) or disable (when `pre` is `None`) start state specialization.
This occurs because without start state specialization, a prefilter
is likely to be less effective. And without a prefilter, start state
specialization is usually pointless.

By default no prefilter is set.

# Example

```
use regex_automata::{
    hybrid::dfa::DFA,
    util::prefilter::Prefilter,
    Input, HalfMatch, MatchKind,
};

let pre = Prefilter::new(MatchKind::LeftmostFirst, &["foo", "bar"]);
let re = DFA::builder()
    .configure(DFA::config().prefilter(pre))
    .build(r"(foo|bar)[a-z]+")?;
let mut cache = re.create_cache();
let input = Input::new("foo1 barfox bar");
assert_eq!(
    Some(HalfMatch::must(0, 11)),
    re.try_search_fwd(&mut cache, &input)?,
);

# Ok::<(), Box<dyn std::error::Error>>(())
```

Be warned though that an incorrect prefilter can lead to incorrect
results!

```
use regex_automata::{
    hybrid::dfa::DFA,
    util::prefilter::Prefilter,
    Input, HalfMatch, MatchKind,
};

let pre = Prefilter::new(MatchKind::LeftmostFirst, &["foo", "car"]);
let re = DFA::builder()
    .configure(DFA::config().prefilter(pre))
    .build(r"(foo|bar)[a-z]+")?;
let mut cache = re.create_cache();
let input = Input::new("foo1 barfox bar");
assert_eq!(
    // No match reported even though there clearly is one!
    None,
    re.try_search_fwd(&mut cache, &input)?,
);

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn prefilter(self: Self, pre: Option<Prefilter>) -> Config
```



## regex_automata::hybrid::dfa::Config::specialize_start_states

*Function*

Enable specializing start states in the lazy DFA.

When start states are specialized, an implementor of a search routine
using a lazy DFA can tell when the search has entered a starting state.
When start states aren't specialized, then it is impossible to know
whether the search has entered a start state.

Ideally, this option wouldn't need to exist and we could always
specialize start states. The problem is that start states can be quite
active. This in turn means that an efficient search routine is likely
to ping-pong between a heavily optimized hot loop that handles most
states and to a less optimized specialized handling of start states.
This causes branches to get heavily mispredicted and overall can
materially decrease throughput. Therefore, specializing start states
should only be enabled when it is needed.

Knowing whether a search is in a start state is typically useful when a
prefilter is active for the search. A prefilter is typically only run
when in a start state and a prefilter can greatly accelerate a search.
Therefore, the possible cost of specializing start states is worth it
in this case. Otherwise, if you have no prefilter, there is likely no
reason to specialize start states.

This is disabled by default, but note that it is automatically
enabled (or disabled) if [`Config::prefilter`] is set. Namely, unless
`specialize_start_states` has already been set, [`Config::prefilter`]
will automatically enable or disable it based on whether a prefilter
is present or not, respectively. This is done because a prefilter's
effectiveness is rooted in being executed whenever the DFA is in a
start state, and that's only possible to do when they are specialized.

Note that it is plausibly reasonable to _disable_ this option
explicitly while _enabling_ a prefilter. In that case, a prefilter
will still be run at the beginning of a search, but never again. This
in theory could strike a good balance if you're in a situation where a
prefilter is likely to produce many false positive candidates.

# Example

This example shows how to enable start state specialization and then
shows how to check whether a state is a start state or not.

```
use regex_automata::{hybrid::dfa::DFA, MatchError, Input};

let dfa = DFA::builder()
    .configure(DFA::config().specialize_start_states(true))
    .build(r"[a-z]+")?;
let mut cache = dfa.create_cache();

let haystack = "123 foobar 4567".as_bytes();
let sid = dfa.start_state_forward(&mut cache, &Input::new(haystack))?;
// The ID returned by 'start_state_forward' will always be tagged as
// a start state when start state specialization is enabled.
assert!(sid.is_tagged());
assert!(sid.is_start());

# Ok::<(), Box<dyn std::error::Error>>(())
```

Compare the above with the default lazy DFA configuration where
start states are _not_ specialized. In this case, the start state
is not tagged and `sid.is_start()` returns false.

```
use regex_automata::{hybrid::dfa::DFA, MatchError, Input};

let dfa = DFA::new(r"[a-z]+")?;
let mut cache = dfa.create_cache();

let haystack = "123 foobar 4567".as_bytes();
let sid = dfa.start_state_forward(&mut cache, &Input::new(haystack))?;
// Start states are not tagged in the default configuration!
assert!(!sid.is_tagged());
assert!(!sid.is_start());

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn specialize_start_states(self: Self, yes: bool) -> Config
```



## regex_automata::hybrid::dfa::Config::starts_for_each_pattern

*Function*

Whether to compile a separate start state for each pattern in the
lazy DFA.

When enabled, a separate **anchored** start state is added for each
pattern in the lazy DFA. When this start state is used, then the DFA
will only search for matches for the pattern specified, even if there
are other patterns in the DFA.

The main downside of this option is that it can potentially increase
the size of the DFA and/or increase the time it takes to build the
DFA at search time. However, since this is configuration for a lazy
DFA, these states aren't actually built unless they're used. Enabling
this isn't necessarily free, however, as it may result in higher cache
usage.

There are a few reasons one might want to enable this (it's disabled
by default):

1. When looking for the start of an overlapping match (using a reverse
DFA), doing it correctly requires starting the reverse search using the
starting state of the pattern that matched in the forward direction.
Indeed, when building a [`Regex`](crate::hybrid::regex::Regex), it
will automatically enable this option when building the reverse DFA
internally.
2. When you want to use a DFA with multiple patterns to both search
for matches of any pattern or to search for anchored matches of one
particular pattern while using the same DFA. (Otherwise, you would need
to compile a new DFA for each pattern.)

By default this is disabled.

# Example

This example shows how to use this option to permit the same lazy DFA
to run both general searches for any pattern and anchored searches for
a specific pattern.

```
use regex_automata::{
    hybrid::dfa::DFA,
    Anchored, HalfMatch, Input, PatternID,
};

let dfa = DFA::builder()
    .configure(DFA::config().starts_for_each_pattern(true))
    .build_many(&[r"[a-z0-9]{6}", r"[a-z][a-z0-9]{5}"])?;
let mut cache = dfa.create_cache();
let haystack = "bar foo123";

// Here's a normal unanchored search that looks for any pattern.
let expected = HalfMatch::must(0, 10);
let input = Input::new(haystack);
assert_eq!(Some(expected), dfa.try_search_fwd(&mut cache, &input)?);
// We can also do a normal anchored search for any pattern. Since it's
// an anchored search, we position the start of the search where we
// know the match will begin.
let expected = HalfMatch::must(0, 10);
let input = Input::new(haystack).range(4..);
assert_eq!(Some(expected), dfa.try_search_fwd(&mut cache, &input)?);
// Since we compiled anchored start states for each pattern, we can
// also look for matches of other patterns explicitly, even if a
// different pattern would have normally matched.
let expected = HalfMatch::must(1, 10);
let input = Input::new(haystack)
    .range(4..)
    .anchored(Anchored::Pattern(PatternID::must(1)));
assert_eq!(Some(expected), dfa.try_search_fwd(&mut cache, &input)?);

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn starts_for_each_pattern(self: Self, yes: bool) -> Config
```



## regex_automata::hybrid::dfa::Config::unicode_word_boundary

*Function*

Heuristically enable Unicode word boundaries.

When set, this will attempt to implement Unicode word boundaries as if
they were ASCII word boundaries. This only works when the search input
is ASCII only. If a non-ASCII byte is observed while searching, then a
[`MatchError::quit`] error is returned.

A possible alternative to enabling this option is to simply use an
ASCII word boundary, e.g., via `(?-u:\b)`. The main reason to use this
option is if you absolutely need Unicode support. This option lets one
use a fast search implementation (a DFA) for some potentially very
common cases, while providing the option to fall back to some other
regex engine to handle the general case when an error is returned.

If the pattern provided has no Unicode word boundary in it, then this
option has no effect. (That is, quitting on a non-ASCII byte only
occurs when this option is enabled _and_ a Unicode word boundary is
present in the pattern.)

This is almost equivalent to setting all non-ASCII bytes to be quit
bytes. The only difference is that this will cause non-ASCII bytes to
be quit bytes _only_ when a Unicode word boundary is present in the
pattern.

When enabling this option, callers _must_ be prepared to
handle a [`MatchError`] error during search. When using a
[`Regex`](crate::hybrid::regex::Regex), this corresponds to using the
`try_` suite of methods. Alternatively, if callers can guarantee that
their input is ASCII only, then a [`MatchError::quit`] error will never
be returned while searching.

This is disabled by default.

# Example

This example shows how to heuristically enable Unicode word boundaries
in a pattern. It also shows what happens when a search comes across a
non-ASCII byte.

```
use regex_automata::{
    hybrid::dfa::DFA,
    HalfMatch, Input, MatchError,
};

let dfa = DFA::builder()
    .configure(DFA::config().unicode_word_boundary(true))
    .build(r"\b[0-9]+\b")?;
let mut cache = dfa.create_cache();

// The match occurs before the search ever observes the snowman
// character, so no error occurs.
let haystack = "foo 123  ☃";
let expected = Some(HalfMatch::must(0, 7));
let got = dfa.try_search_fwd(&mut cache, &Input::new(haystack))?;
assert_eq!(expected, got);

// Notice that this search fails, even though the snowman character
// occurs after the ending match offset. This is because search
// routines read one byte past the end of the search to account for
// look-around, and indeed, this is required here to determine whether
// the trailing \b matches.
let haystack = "foo 123 ☃";
let expected = MatchError::quit(0xE2, 8);
let got = dfa.try_search_fwd(&mut cache, &Input::new(haystack));
assert_eq!(Err(expected), got);

// Another example is executing a search where the span of the haystack
// we specify is all ASCII, but there is non-ASCII just before it. This
// correctly also reports an error.
let input = Input::new("β123").range(2..);
let expected = MatchError::quit(0xB2, 1);
let got = dfa.try_search_fwd(&mut cache, &input);
assert_eq!(Err(expected), got);

// And similarly for the trailing word boundary.
let input = Input::new("123β").range(..3);
let expected = MatchError::quit(0xCE, 3);
let got = dfa.try_search_fwd(&mut cache, &input);
assert_eq!(Err(expected), got);

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn unicode_word_boundary(self: Self, yes: bool) -> Config
```



